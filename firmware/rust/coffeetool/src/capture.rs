//! Conversion d'une capture HF en fichier Decent JSON (« shot file » lu par
//! visualizer.coffee). La conversion est pure : valeur JSON en entrée, valeur
//! JSON en sortie. Seule `convert_file` touche au disque.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde_json::{Map, Value, json};

const SCHEMA_V3: &str = "coffeeflow.hf_capture.v3";
const SCHEMA_V4: &str = "coffeeflow.hf_capture.v4";

/// Bits de `flags` d'un échantillon (voir l'export de la capture).
pub(crate) const PRESSURE_VALID: u64 = 0x01;
pub(crate) const SCALE_PRESENT: u64 = 0x04;

/// Fenêtre du débit calculé sur le poids, comme le débit balance de l'écran.
const WEIGHT_FLOW_WINDOW_MS: f64 = 2000.0;

/// Recette saisie par l'utilisateur, reportée dans `app.data.settings`.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Recipe {
    pub grinder: Option<String>,
    pub setting: Option<String>,
    pub tds: Option<f64>,
    pub enjoyment: Option<u8>,
    pub notes: Option<String>,
    pub bean_brand: Option<String>,
    pub bean_type: Option<String>,
    pub roast_date: Option<String>,
}

/// Version de capture acceptée. Une version de plus s'ajoute ici et dans
/// `segment_of`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Version {
    V3,
    /// Nombre de phases du profil embarqué : les gouttes viennent après.
    V4 {
        phases: u32,
    },
}

pub(crate) fn version_of(capture: &Value) -> Result<Version> {
    match capture.get("schema").and_then(Value::as_str) {
        Some(SCHEMA_V3) => Ok(Version::V3),
        Some(SCHEMA_V4) => {
            let phases = capture
                .pointer("/profile/phases")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            if phases == 0 {
                bail!("capture {SCHEMA_V4} sans phases de profil (`profile.phases`)");
            }
            Ok(Version::V4 {
                phases: phases as u32,
            })
        }
        Some(other) => {
            bail!("schéma `{other}` non pris en charge (seuls {SCHEMA_V3} et {SCHEMA_V4} le sont)")
        }
        None => bail!("pas de champ `schema` : ce n'est pas une capture HF"),
    }
}

/// Numéro du segment à partir de 1, ou `None` hors infusion (pré-chauffe,
/// purge) : l'échantillon est alors ignoré avant la première phase.
pub(crate) fn segment_of(version: Version, sample: &Value) -> Option<u32> {
    match version {
        // Un segment par phase du profil, puis les gouttes.
        Version::V4 { phases } => {
            if let Some(index) = sample.get("phase_index").and_then(Value::as_u64) {
                Some(index as u32 + 1)
            } else if sample.get("mode").and_then(Value::as_str) == Some("cooldown") {
                Some(phases + 1)
            } else {
                None
            }
        }
        Version::V3 => match sample.get("mode")?.as_str()? {
            "filling" => Some(1),
            "preinfusion" => Some(2),
            "infusion" => Some(3),
            "cooldown" => Some(4),
            _ => None,
        },
    }
}

/// Grandeur que la phase régule, lue dans le profil embarqué (v4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Control {
    Off,
    Pressure,
    Flow,
}

fn phase_controls(capture: &Value) -> Vec<Control> {
    capture
        .pointer("/profile/phases")
        .and_then(Value::as_array)
        .map(|phases| {
            phases
                .iter()
                .map(
                    |phase| match phase.pointer("/pump/control").and_then(Value::as_str) {
                        Some("pressure") => Control::Pressure,
                        Some("flow") => Control::Flow,
                        _ => Control::Off,
                    },
                )
                .collect()
        })
        .unwrap_or_default()
}

/// Consignes à tracer, à la façon d'un profil Decent : seule la grandeur que
/// la phase régule a un objectif, l'autre vaut 0. Les limites (2,75 bar d'une
/// pré-infusion en débit, 9 ml/s d'une infusion en pression) n'en sont pas :
/// tracées, elles passent pour des objectifs. Dans une phase en pression, la
/// consigne de la capture n'existe que quand la pression tient la pompe (et
/// devient celle de la cascade au débit en tasse) : la dernière consigne de
/// pression de la phase est gardée, à défaut la valeur du profil.
pub(crate) fn v4_goals(capture: &Value, samples: &[Value]) -> (Vec<f64>, Vec<f64>) {
    let controls = phase_controls(capture);
    let profile_pressure = |index: usize| {
        capture
            .pointer(&format!("/profile/phases/{index}/pump/pressure_bar"))
            .and_then(Value::as_f64)
    };
    let mut pressure_goal = Vec::with_capacity(samples.len());
    let mut flow_goal = Vec::with_capacity(samples.len());
    let mut held: Option<(usize, f64)> = None;
    for s in samples {
        let index = s
            .get("phase_index")
            .and_then(Value::as_u64)
            .map(|i| i as usize);
        let control = index
            .and_then(|i| controls.get(i).copied())
            .unwrap_or(Control::Off);
        match (control, index) {
            (Control::Pressure, Some(i)) => {
                let regulation = s.get("regulation").and_then(Value::as_str);
                let own = matches!(regulation, None | Some("pressure"));
                if let Some(setpoint) = num(s, "pressure_setpoint_bar").filter(|_| own) {
                    held = Some((i, setpoint));
                }
                let goal = match held {
                    Some((phase, setpoint)) if phase == i => setpoint,
                    _ => profile_pressure(i).unwrap_or(0.0),
                };
                pressure_goal.push(goal);
                flow_goal.push(0.0);
            }
            (Control::Flow, Some(_)) => {
                pressure_goal.push(0.0);
                flow_goal.push(num(s, "flow_setpoint_ml_s").unwrap_or(0.0));
            }
            _ => {
                pressure_goal.push(0.0);
                flow_goal.push(0.0);
            }
        }
    }
    (pressure_goal, flow_goal)
}

/// Pompe arrêtée : le Digmesa garde sa dernière lecture tant qu'aucun délai
/// sans impulsion ne l'a remise à zéro (≈ 3 s après l'arrêt), ce n'est pas un
/// débit.
pub(crate) fn pump_stopped(sample: &Value) -> bool {
    num(sample, "pump_pct_reported")
        .or_else(|| num(sample, "pump_pct_commanded"))
        .is_some_and(|pct| pct <= 0.0)
}

/// Débit balance, g/s : poids gagné sur les 2 dernières secondes ; au début,
/// sur ce qui est écoulé depuis le premier échantillon. 0 sans balance.
pub(crate) fn weight_flow(times: &[f64], weight: &[Option<f64>]) -> Vec<f64> {
    let mut by_weight = Vec::with_capacity(times.len());
    let mut start = 0;
    for i in 0..times.len() {
        while times[i] - times[start] > WEIGHT_FLOW_WINDOW_MS {
            start += 1;
        }
        let rate = match (weight[i], weight[start]) {
            (Some(now), Some(then)) if times[i] > times[start] => {
                (now - then) / ((times[i] - times[start]) / 1000.0)
            }
            _ => 0.0,
        };
        by_weight.push(rate);
    }
    by_weight
}

pub(crate) fn num(sample: &Value, key: &str) -> Option<f64> {
    sample.get(key).and_then(Value::as_f64)
}

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

/// Échantillons à convertir : à partir du premier de la première phase. Après
/// elle, tout reste : un retour à un mode hors infusion (purge en fin de
/// capture) ne coupe pas la série, il garde le dernier segment.
pub(crate) fn brew_samples(version: Version, samples: &[Value]) -> Result<&[Value]> {
    let first = samples
        .iter()
        .position(|s| segment_of(version, s) == Some(1))
        .context("aucun échantillon de la première phase : pas d'infusion à convertir")?;
    Ok(&samples[first..])
}

/// Contrôles communs aux deux formats : schéma, origine, échantillons.
pub(crate) fn checked(capture: &Value) -> Result<(Version, &[Value])> {
    let version = version_of(capture)?;
    let origin = capture.get("origin").and_then(Value::as_str).unwrap_or("");
    if origin != "brew" {
        bail!("origine `{origin}` refusée : seule une infusion (`brew`) se convertit");
    }
    let samples = capture
        .get("samples")
        .and_then(Value::as_array)
        .context("capture sans tableau `samples`")?;
    Ok((version, brew_samples(version, samples)?))
}

/// Convertit une capture `brew` en Decent JSON.
pub fn convert(capture: &Value, recipe: &Recipe) -> Result<Value> {
    let (version, samples) = checked(capture)?;

    let t0 = num(&samples[0], "t_ms").context("échantillon sans `t_ms`")?;
    let weight0 = num(&samples[0], "weight_g").unwrap_or(0.0);
    let volume0 = num(&samples[0], "volume_ml").unwrap_or(0.0);
    let brew_temperature = capture
        .pointer(match version {
            Version::V3 => "/profile/heating/brew_temperature_c",
            Version::V4 { .. } => "/profile/temperature_c",
        })
        .and_then(Value::as_f64)
        .unwrap_or(0.0);

    let n = samples.len();
    let mut elapsed = Vec::with_capacity(n);
    let mut pressure = Vec::with_capacity(n);
    let mut pressure_goal: Vec<f64> = Vec::with_capacity(n);
    let mut flow = Vec::with_capacity(n);
    let mut weight = Vec::with_capacity(n);
    let mut water = Vec::with_capacity(n);
    let mut mix = Vec::with_capacity(n);
    let mut basket: Vec<f64> = Vec::with_capacity(n);
    let mut scace_seen = false;
    let mut state = Vec::with_capacity(n);
    let mut times = Vec::with_capacity(n);
    let mut last_segment = 1;
    let mut flow_goal = Vec::new();
    if matches!(version, Version::V4 { .. }) {
        (pressure_goal, flow_goal) = v4_goals(capture, samples);
    }
    for s in samples {
        let t = num(s, "t_ms").unwrap_or(t0);
        times.push(t);
        elapsed.push(round3((t - t0) / 1000.0));
        let flags = s.get("flags").and_then(Value::as_u64).unwrap_or(0);
        pressure.push(if flags & PRESSURE_VALID != 0 {
            num(s, "pressure_bar").unwrap_or(0.0)
        } else {
            0.0
        });
        if version == Version::V3 {
            pressure_goal.push(num(s, "pressure_setpoint_bar").unwrap_or(0.0));
        }
        flow.push(if pump_stopped(s) {
            0.0
        } else {
            num(s, "flow_ml_s").unwrap_or(0.0)
        });
        weight.push(if flags & SCALE_PRESENT != 0 {
            Some(num(s, "weight_g").unwrap_or(0.0) - weight0)
        } else {
            None
        });
        water.push(num(s, "volume_ml").unwrap_or(0.0) - volume0);
        mix.push(num(s, "boiler_temperature_c").unwrap_or(0.0));
        match num(s, "scace_temperature_c") {
            Some(v) => {
                scace_seen = true;
                basket.push(v);
            }
            None => basket.push(0.0),
        }
        if let Some(segment) = segment_of(version, s) {
            last_segment = segment;
        }
        state.push(last_segment);
    }

    let by_weight = weight_flow(&times, &weight);

    let resistance: Vec<f64> = pressure
        .iter()
        .zip(&flow)
        .map(|(p, q)| if *q > 0.05 { p / (q * q) } else { 0.0 })
        .collect();
    let resistance_by_weight: Vec<f64> = pressure
        .iter()
        .zip(&by_weight)
        .map(|(p, q)| if *q > 0.05 { p / (q * q) } else { 0.0 })
        .collect();

    let weight_series: Vec<f64> = weight.iter().map(|w| w.unwrap_or(0.0)).collect();
    let final_weight = weight_series.last().copied().unwrap_or(0.0);
    let duration = elapsed.last().copied().unwrap_or(0.0);
    let started = capture
        .get("started_at_unix_s")
        .and_then(Value::as_i64)
        .unwrap_or(0);
    // `t_ms` compte depuis le départ de la capture.
    let offset = times[0] / 1000.0;
    let timestamp = if started > 0 {
        started + offset.round() as i64
    } else {
        0
    };

    let dose = capture.pointer("/profile/dose_g").and_then(Value::as_f64);
    let mut settings = Map::new();
    if let Some(dose) = dose {
        settings.insert("bean_weight".into(), json!(trim(dose)));
    }
    settings.insert("drink_weight".into(), json!(trim(final_weight)));
    let text = |settings: &mut Map<String, Value>, key: &str, value: &Option<String>| {
        if let Some(value) = value {
            settings.insert(key.into(), json!(value));
        }
    };
    text(&mut settings, "grinder_model", &recipe.grinder);
    text(&mut settings, "grinder_setting", &recipe.setting);
    if let Some(tds) = recipe.tds {
        settings.insert("drink_tds".into(), json!(trim(tds)));
        if let Some(dose) = dose.filter(|d| *d > 0.0) {
            settings.insert("drink_ey".into(), json!(trim(tds * final_weight / dose)));
        }
    }
    if let Some(enjoyment) = recipe.enjoyment {
        settings.insert("espresso_enjoyment".into(), json!(enjoyment.to_string()));
    }
    text(&mut settings, "espresso_notes", &recipe.notes);
    text(&mut settings, "bean_brand", &recipe.bean_brand);
    text(&mut settings, "bean_type", &recipe.bean_type);
    text(&mut settings, "roast_date", &recipe.roast_date);

    let mut temperature = Map::new();
    if scace_seen {
        temperature.insert("basket".into(), json!(basket));
    }
    temperature.insert("mix".into(), json!(mix));
    temperature.insert("goal".into(), json!(vec![brew_temperature; n]));

    let title = capture
        .pointer("/profile/name")
        .and_then(Value::as_str)
        .unwrap_or("coffeeflow");
    let mut profile = Map::new();
    profile.insert("title".into(), json!(title));
    if let Some(full) = capture.get("profile") {
        profile.insert("coffeeflow".into(), full.clone());
    }

    let mut flow_series = json!({
        "flow": flow,
        "by_weight": by_weight,
        "by_weight_raw": by_weight,
    });
    // La consigne de débit n'existe qu'à partir de la v4.
    if matches!(version, Version::V4 { .. }) {
        flow_series["goal"] = json!(flow_goal);
    }

    Ok(json!({
        "version": "2",
        "clock": timestamp,
        "timestamp": timestamp,
        "date": date_text(timestamp),
        "elapsed": elapsed,
        "timers": { "start": 0.0, "end": duration },
        "pressure": { "pressure": pressure, "goal": pressure_goal },
        "flow": flow_series,
        "temperature": temperature,
        "totals": { "weight": weight_series, "water_dispensed": water },
        "resistance": { "resistance": resistance, "by_weight": resistance_by_weight },
        "state_change": state,
        "profile": profile,
        "meta": {
            "coffeeflow": {
                "schema": capture["schema"],
                "firmware": capture.get("firmware").cloned().unwrap_or(Value::Null),
            }
        },
        "app": {
            "app_name": "coffeeflow",
            "data": { "settings": settings },
        },
    }))
}

/// Nombre sans zéros inutiles, en texte comme les réglages Decent.
fn trim(value: f64) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn date_text(timestamp: i64) -> String {
    use chrono::TimeZone;
    chrono::Local
        .timestamp_opt(timestamp, 0)
        .single()
        .map(|d| d.format("%a %b %d %H:%M:%S %Z %Y").to_string())
        .unwrap_or_default()
}

/// `x.json` donne `x.decent.json`, à côté de l'entrée.
/// Format de sortie de `capture convert`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// Decent JSON (visualizer.coffee).
    Decent,
    /// Export JSON d'une infusion Gaggimate (historique, mybrewfolio.com).
    Gaggimate,
    /// Journal binaire `.slog` de Gaggimate.
    Slog,
}

pub fn default_output(input: &Path, format: Format) -> PathBuf {
    let stem = input
        .file_stem()
        .map_or_else(|| "capture".into(), |s| s.to_string_lossy().into_owned());
    let extension = match format {
        Format::Decent => "decent.json",
        Format::Gaggimate => "gaggimate.json",
        Format::Slog => "slog",
    };
    input.with_file_name(format!("{stem}.{extension}"))
}

/// Lit la capture, la convertit, écrit le résultat ; rend le chemin écrit.
pub fn convert_file(
    input: &Path,
    output: Option<&Path>,
    force: bool,
    recipe: &Recipe,
    format: Format,
) -> Result<PathBuf> {
    let output = output.map_or_else(|| default_output(input, format), Path::to_path_buf);
    if output.exists() && !force {
        bail!("{} existe déjà (--force pour l'écraser)", output.display());
    }
    let text = std::fs::read_to_string(input)
        .with_context(|| format!("lecture de {}", input.display()))?;
    let capture: Value = serde_json::from_str(&text)
        .with_context(|| format!("{} n'est pas du JSON", input.display()))?;
    let bytes = match format {
        Format::Decent => serde_json::to_vec(&convert(&capture, recipe)?)?,
        Format::Gaggimate => serde_json::to_vec(&crate::gaggimate::json(&capture, recipe)?)?,
        Format::Slog => crate::gaggimate::slog(&capture)?,
    };
    std::fs::write(&output, bytes).with_context(|| format!("écriture de {}", output.display()))?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(t_ms: u64, mode: &str, weight: f64, volume: f64, scace: Option<f64>) -> Value {
        json!({
            "t_ms": t_ms, "mode": mode, "flags": 0x07,
            "pressure_bar": 1.0 + t_ms as f64 / 1000.0,
            "pressure_setpoint_bar": 9.0,
            "flow_ml_s": 1.5, "volume_ml": volume, "weight_g": weight,
            "boiler_temperature_c": 90.0, "scace_temperature_c": scace,
        })
    }

    fn capture(scace: Option<f64>) -> Value {
        json!({
            "schema": SCHEMA_V3, "origin": "brew",
            "started_at_us": 1_000_000, "started_at_unix_s": 1_000_000,
            "profile": { "name": "single", "dose_g": 10.0,
                         "heating": { "brew_temperature_c": 90.0 } },
            "samples": [
                sample(1000, "thermal_preheat", 5.0, 3.0, scace),
                sample(2000, "filling", 5.0, 3.0, scace),
                sample(3000, "preinfusion", 5.0, 5.0, scace),
                sample(4000, "infusion", 7.0, 8.0, scace),
                sample(5000, "infusion", 11.0, 12.0, scace),
                sample(6000, "cooldown", 14.0, 12.0, scace),
            ],
        })
    }

    /// Capture v4 : pré-chauffe, trois phases (remplissage, pré-infusion,
    /// brew), gouttes.
    fn capture_v4() -> Value {
        let phase = |t_ms, mode: &str, weight, volume, index: Value, flow_goal: Value| {
            let mut s = sample(t_ms, mode, weight, volume, None);
            s["phase_index"] = index;
            s["flow_setpoint_ml_s"] = flow_goal;
            s
        };
        json!({
            "schema": SCHEMA_V4, "origin": "brew",
            "started_at_us": 1_000_000, "started_at_unix_s": 1_000_000,
            "profile": {
                "format": 1, "name": "lungo", "dose_g": 14.5, "temperature_c": 92.5,
                "phases": [
                    { "name": "fill", "kind": "filling",
                      "pump": { "control": "flow", "flow_ml_s": 4.5 } },
                    { "name": "soak", "kind": "preinfusion",
                      "pump": { "control": "flow", "pressure_bar": 2.75, "flow_ml_s": 2.8 } },
                    { "name": "pull", "kind": "brew",
                      "pump": { "control": "pressure", "pressure_bar": 9.0, "flow_ml_s": 2.0 } },
                ],
            },
            "samples": [
                phase(1000, "thermal_preheat", 5.0, 3.0, json!(null), json!(null)),
                phase(2000, "filling", 5.0, 3.0, json!(0), json!(4.5)),
                phase(3000, "preinfusion", 5.0, 5.0, json!(1), json!(2.8)),
                phase(4000, "infusion", 7.0, 8.0, json!(2), json!(null)),
                phase(5000, "infusion", 11.0, 12.0, json!(2), json!(2.0)),
                phase(6000, "cooldown", 14.0, 12.0, json!(null), json!(null)),
            ],
        })
    }

    #[test]
    fn v4_numbers_segments_by_phase_and_drips_after_the_last_phase() {
        let shot = convert(&capture_v4(), &Recipe::default()).unwrap();
        // pré-chauffe retirée, phases 1 à 3, gouttes = 4
        assert_eq!(shot["elapsed"], json!([0.0, 1.0, 2.0, 3.0, 4.0]));
        assert_eq!(shot["state_change"], json!([1, 2, 3, 3, 4]));
        assert_eq!(shot["timestamp"], json!(1_000_002));
    }

    #[test]
    fn v4_two_phases_of_the_same_kind_stay_two_segments() {
        let mut capture = capture_v4();
        capture["profile"]["phases"]
            .as_array_mut()
            .unwrap()
            .push(json!({ "name": "finish", "kind": "brew" }));
        capture["samples"][4]["phase_index"] = json!(3);
        let shot = convert(&capture, &Recipe::default()).unwrap();
        assert_eq!(shot["state_change"], json!([1, 2, 3, 4, 5]));
    }

    #[test]
    fn v4_goals_and_recipe_come_from_the_profile() {
        let shot = convert(&capture_v4(), &Recipe::default()).unwrap();
        assert_eq!(
            shot["temperature"]["goal"],
            json!([92.5, 92.5, 92.5, 92.5, 92.5])
        );
        // Seule la grandeur régulée a un objectif : la limite de 2 ml/s de
        // la phase en pression n'est pas tracée.
        assert_eq!(shot["flow"]["goal"], json!([4.5, 2.8, 0.0, 0.0, 0.0]));
        assert_eq!(shot["pressure"]["goal"], json!([0.0, 0.0, 9.0, 9.0, 0.0]));
        assert_eq!(shot["profile"]["title"], json!("lungo"));
        assert_eq!(
            shot["app"]["data"]["settings"]["bean_weight"],
            json!("14.5")
        );
        // v3 : pas de consigne de débit
        let v3 = convert(&capture(None), &Recipe::default()).unwrap();
        assert!(v3["flow"].get("goal").is_none());
    }

    #[test]
    fn v4_pressure_goal_holds_while_another_loop_has_the_pump() {
        let mut capture = capture_v4();
        // Pré-infusion tenue par la limite de pression : pas d'objectif de
        // pression dans une phase en débit.
        capture["samples"][2]["regulation"] = json!("pressure_limit");
        capture["samples"][2]["pressure_setpoint_bar"] = json!(2.75);
        // Infusion : la limite de débit, puis la cascade, prennent la main.
        capture["samples"][3]["regulation"] = json!("pump_flow_limit");
        capture["samples"][3]["pressure_setpoint_bar"] = json!(null);
        capture["samples"][4]["regulation"] = json!("cup_flow");
        capture["samples"][4]["pressure_setpoint_bar"] = json!(7.3);
        let shot = convert(&capture, &Recipe::default()).unwrap();
        // Sans consigne de pression vue dans la phase : celle du profil.
        assert_eq!(shot["pressure"]["goal"], json!([0.0, 0.0, 9.0, 9.0, 0.0]));
        // Une consigne vue dans la phase (rampe) est gardée ensuite.
        capture["samples"][3]["regulation"] = json!("pressure");
        capture["samples"][3]["pressure_setpoint_bar"] = json!(8.5);
        let shot = convert(&capture, &Recipe::default()).unwrap();
        assert_eq!(shot["pressure"]["goal"], json!([0.0, 0.0, 8.5, 8.5, 0.0]));
    }

    #[test]
    fn flow_is_zero_once_the_pump_is_stopped() {
        let mut capture = capture_v4();
        capture["samples"][5]["pump_pct_reported"] = json!(0);
        capture["samples"][4]["pump_pct_reported"] = json!(45);
        let shot = convert(&capture, &Recipe::default()).unwrap();
        assert_eq!(shot["flow"]["flow"], json!([1.5, 1.5, 1.5, 1.5, 0.0]));
    }

    #[test]
    fn v4_series_have_the_length_of_elapsed() {
        let shot = convert(&capture_v4(), &Recipe::default()).unwrap();
        for path in [
            "/flow/goal",
            "/pressure/goal",
            "/state_change",
            "/totals/weight",
        ] {
            assert_eq!(
                shot.pointer(path).unwrap().as_array().unwrap().len(),
                5,
                "{path}"
            );
        }
    }

    #[test]
    fn v4_without_a_started_phase_or_profile_phases_is_refused() {
        let mut capture = capture_v4();
        for s in capture["samples"].as_array_mut().unwrap() {
            s["phase_index"] = json!(null);
        }
        let error = convert(&capture, &Recipe::default())
            .unwrap_err()
            .to_string();
        assert!(error.contains("première phase"), "{error}");
        let mut capture = capture_v4();
        capture["profile"] = json!(null);
        let error = convert(&capture, &Recipe::default())
            .unwrap_err()
            .to_string();
        assert!(error.contains("profile.phases"), "{error}");
    }

    #[test]
    fn time_starts_at_first_filling_sample() {
        let shot = convert(&capture(None), &Recipe::default()).unwrap();
        assert_eq!(shot["elapsed"], json!([0.0, 1.0, 2.0, 3.0, 4.0]));
        assert_eq!(shot["timers"]["end"], json!(4.0));
        // le remplissage commence 2 s après le départ de la capture
        assert_eq!(shot["timestamp"], json!(1_000_002));
    }

    #[test]
    fn series_have_the_length_of_elapsed() {
        let shot = convert(&capture(Some(88.0)), &Recipe::default()).unwrap();
        let n = shot["elapsed"].as_array().unwrap().len();
        for path in [
            "/pressure/pressure",
            "/pressure/goal",
            "/flow/flow",
            "/flow/by_weight",
            "/flow/by_weight_raw",
            "/temperature/basket",
            "/temperature/mix",
            "/temperature/goal",
            "/totals/weight",
            "/totals/water_dispensed",
            "/resistance/resistance",
            "/state_change",
        ] {
            assert_eq!(
                shot.pointer(path).unwrap().as_array().unwrap().len(),
                n,
                "{path}"
            );
        }
    }

    #[test]
    fn state_change_numbers_segments() {
        let shot = convert(&capture(None), &Recipe::default()).unwrap();
        assert_eq!(shot["state_change"], json!([1, 2, 3, 3, 4]));
    }

    #[test]
    fn totals_are_relative_to_filling_start() {
        let shot = convert(&capture(None), &Recipe::default()).unwrap();
        assert_eq!(shot["totals"]["weight"], json!([0.0, 0.0, 2.0, 6.0, 9.0]));
        assert_eq!(
            shot["totals"]["water_dispensed"],
            json!([0.0, 2.0, 5.0, 9.0, 9.0])
        );
        assert_eq!(shot["app"]["data"]["settings"]["drink_weight"], json!("9"));
        assert_eq!(shot["app"]["data"]["settings"]["bean_weight"], json!("10"));
    }

    #[test]
    fn weight_flow_uses_two_second_window() {
        let shot = convert(&capture(None), &Recipe::default()).unwrap();
        // poids 0, 0, 2, 6, 9 : au dernier point, (9 - 2) / 2
        assert_eq!(shot["flow"]["by_weight"], json!([0.0, 0.0, 1.0, 3.0, 3.5]));
    }

    #[test]
    fn basket_series_is_omitted_without_scace() {
        let without = convert(&capture(None), &Recipe::default()).unwrap();
        assert!(without["temperature"].get("basket").is_none());
        let with = convert(&capture(Some(88.0)), &Recipe::default()).unwrap();
        assert_eq!(with["temperature"]["basket"][0], json!(88.0));
    }

    #[test]
    fn other_schema_and_origin_are_refused() {
        let mut other = capture(None);
        other["schema"] = json!("coffeeflow.hf_capture.v2");
        let error = convert(&other, &Recipe::default()).unwrap_err().to_string();
        assert!(error.contains("hf_capture.v2"), "{error}");
        let mut other = capture(None);
        other["origin"] = json!("set_actuators");
        let error = convert(&other, &Recipe::default()).unwrap_err().to_string();
        assert!(error.contains("set_actuators"), "{error}");
    }

    #[test]
    fn extraction_yield_needs_dose() {
        let recipe = Recipe {
            tds: Some(9.0),
            enjoyment: Some(80),
            ..Recipe::default()
        };
        let shot = convert(&capture(None), &recipe).unwrap();
        let settings = &shot["app"]["data"]["settings"];
        assert_eq!(settings["drink_tds"], json!("9"));
        assert_eq!(settings["drink_ey"], json!("8.1")); // 9 × 9 g ÷ 10 g
        assert_eq!(settings["espresso_enjoyment"], json!("80"));
        let mut no_dose = capture(None);
        no_dose["profile"].as_object_mut().unwrap().remove("dose_g");
        let shot = convert(&no_dose, &recipe).unwrap();
        assert!(shot["app"]["data"]["settings"].get("drink_ey").is_none());
    }

    #[test]
    fn default_output_sits_next_to_input() {
        assert_eq!(
            default_output(Path::new("/a/b/x.json"), Format::Decent),
            PathBuf::from("/a/b/x.decent.json")
        );
        assert_eq!(
            default_output(Path::new("/a/b/x.json"), Format::Gaggimate),
            PathBuf::from("/a/b/x.gaggimate.json")
        );
        assert_eq!(
            default_output(Path::new("/a/b/x.json"), Format::Slog),
            PathBuf::from("/a/b/x.slog")
        );
    }

    #[test]
    fn existing_output_is_not_overwritten_without_force() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("x.json");
        std::fs::write(&input, capture(None).to_string()).unwrap();
        let recipe = Recipe::default();
        let output = convert_file(&input, None, false, &recipe, Format::Decent).unwrap();
        assert_eq!(output, dir.path().join("x.decent.json"));
        assert!(convert_file(&input, None, false, &recipe, Format::Decent).is_err());
        assert!(convert_file(&input, None, true, &recipe, Format::Decent).is_ok());
    }
}
