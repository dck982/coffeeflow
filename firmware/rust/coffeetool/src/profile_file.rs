//! `profile import` et `profile check` : conversion d'un profil Gaggimate
//! vers notre format de phases, et validation d'un fichier de profil. Tout
//! se fait hors ligne, avec le crate `brew` pour le format et la validation.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use brew::profile::{
    DOSE_G, DURATION_S, FLOW_ML_S, PHASE_NAME_CHARS, PRESSURE_BAR, Range, STOP_LEAD_G,
    TEMPERATURE_C, TRANSITION_LENGTH,
};
use brew::{
    Control, Curve, Exit, Kind, Level, Measure, OPV_LIMIT_BAR, Op, Over, Phase, Profile, Pump,
    Transition,
};
use serde::Deserialize;

use crate::paths;
use crate::profile::ProfileAction;

/// Pompe à 100 % du plafond : le plafond de pompe par défaut est de 60 % et
/// la pompe à vide donne 0,15 ml/s par pour cent. Une consigne de débit
/// au-dessus sature.
const PUMP_CEILING_PCT: f64 = 60.0;
const PUMP_FLOW_PER_PCT_ML_S: f64 = 0.15;
const PUMP_CEILING_FLOW_ML_S: f64 = PUMP_CEILING_PCT * PUMP_FLOW_PER_PCT_ML_S;

/// Durée d'une phase qui se termine au poids chez un profil `standard`.
const STANDARD_PHASE_S: f64 = 300.0;
/// Ratio (poids ÷ dose) à partir duquel l'anticipation d'arrêt passe à 1 g.
const LONG_RATIO: f64 = 3.0;
/// Pression à partir de laquelle une phase est la montée.
const RAMP_PRESSURE_BAR: f32 = 6.0;

// --- Format Gaggimate ---------------------------------------------------

#[derive(Deserialize)]
struct Gaggimate {
    #[serde(default)]
    label: String,
    #[serde(default, rename = "type")]
    kind: Option<String>,
    temperature: Option<f64>,
    dose: Option<f64>,
    #[serde(default)]
    utility: bool,
    #[serde(default)]
    phases: Vec<GPhase>,
}

#[derive(Deserialize)]
struct GPhase {
    #[serde(default)]
    name: String,
    #[serde(default)]
    phase: String,
    #[serde(default = "one")]
    valve: i64,
    #[serde(default)]
    duration: f64,
    #[serde(default)]
    temperature: f64,
    pump: Option<GPump>,
    transition: Option<GTransition>,
    #[serde(default)]
    targets: Vec<GTarget>,
}

fn one() -> i64 {
    1
}

#[derive(Deserialize)]
#[serde(untagged)]
enum GPump {
    Percent(f64),
    Object(GPumpObject),
}

#[derive(Deserialize)]
struct GPumpObject {
    #[serde(default)]
    target: String,
    #[serde(default)]
    pressure: f64,
    #[serde(default)]
    flow: f64,
}

#[derive(Deserialize)]
struct GTransition {
    #[serde(default, rename = "type")]
    curve: String,
    #[serde(default)]
    target: String,
    #[serde(default)]
    duration: f64,
    #[serde(default)]
    adaptive: bool,
}

#[derive(Deserialize)]
struct GTarget {
    #[serde(default, rename = "type")]
    measure: String,
    #[serde(default)]
    operator: String,
    #[serde(default)]
    value: f64,
}

// --- Conversion ---------------------------------------------------------

/// Options de `profile import`.
#[derive(Default)]
pub struct ImportOptions {
    pub name: Option<String>,
    pub dose: Option<f64>,
    pub basket: Option<String>,
    pub stop_lead: Option<f64>,
    pub weight: Option<f64>,
}

#[derive(Debug)]
pub struct Converted {
    pub profile: Profile,
    pub warnings: Vec<String>,
}

/// Arrondit au pas du format ; signale un arrondi qui change la valeur.
fn snap(value: f64, range: Range, what: &str, warnings: &mut Vec<String>) -> f32 {
    let min = range.min as f64;
    // Les pas du format sont des centièmes, des dixièmes ou des demis.
    let step = (range.step as f64 * 1e4).round() / 1e4;
    let snapped = min + ((value - min) / step).round() * step;
    if (snapped - value).abs() > 1e-6 {
        warnings.push(format!("{what} : {value} arrondi à {snapped:.2}"));
    }
    snapped as f32
}

fn is_hold(v: f64) -> bool {
    (v + 1.0).abs() < 1e-9
}

/// Consigne ou limite : −1 vaut « la mesure à l'entrée », une limite à 0
/// n'existe pas, une pression au-dessus de l'OPV est ramenée à 10 bar.
fn level(
    value: f64,
    range: Range,
    is_limit: bool,
    what: &str,
    warnings: &mut Vec<String>,
) -> Option<Level> {
    if is_hold(value) {
        return Some(Level::Hold);
    }
    if is_limit && value == 0.0 {
        return None;
    }
    let mut value = value;
    if range == PRESSURE_BAR && value > OPV_LIMIT_BAR as f64 {
        warnings.push(format!(
            "{what} : {value} bar ramené à {OPV_LIMIT_BAR} bar (OPV)"
        ));
        value = OPV_LIMIT_BAR as f64;
    }
    Some(Level::Value(snap(value, range, what, warnings)))
}

fn convert_pump(pump: &Option<GPump>, at: &str, warnings: &mut Vec<String>) -> Result<Pump> {
    let pump = pump
        .as_ref()
        .ok_or_else(|| anyhow!("{at}, pump : absente"))?;
    let object = match pump {
        GPump::Percent(p) if *p == 0.0 => {
            return Ok(Pump {
                control: Control::Off,
                pressure_bar: None,
                flow_ml_s: None,
            });
        }
        GPump::Percent(p) => {
            bail!("{at}, pump : pourcentage fixe de {p} % : il n'a pas de sens sur notre pompe")
        }
        GPump::Object(o) => o,
    };
    let pressure_what = format!("{at}, pump.pressure");
    let flow_what = format!("{at}, pump.flow");
    match object.target.as_str() {
        "pressure" => Ok(Pump {
            control: Control::Pressure,
            pressure_bar: level(
                object.pressure,
                PRESSURE_BAR,
                false,
                &pressure_what,
                warnings,
            ),
            flow_ml_s: level(object.flow, FLOW_ML_S, true, &flow_what, warnings),
        }),
        "flow" => {
            let flow = level(object.flow, FLOW_ML_S, false, &flow_what, warnings);
            if let Some(Level::Value(v)) = flow
                && v as f64 > PUMP_CEILING_FLOW_ML_S + 1e-6
            {
                warnings.push(format!(
                    "{at} : consigne de débit de {v} ml/s au-dessus du plafond de pompe \
                     (≈ {PUMP_CEILING_FLOW_ML_S} ml/s : {PUMP_CEILING_PCT} % × \
                     {PUMP_FLOW_PER_PCT_ML_S} ml/s par %) ; elle saturera"
                ));
            }
            Ok(Pump {
                control: Control::Flow,
                pressure_bar: level(
                    object.pressure,
                    PRESSURE_BAR,
                    true,
                    &pressure_what,
                    warnings,
                ),
                flow_ml_s: flow,
            })
        }
        other => bail!("{at}, pump.target : « {other} » inconnu (pressure ou flow)"),
    }
}

fn convert_transition(
    t: &Option<GTransition>,
    at: &str,
    warnings: &mut Vec<String>,
) -> Result<Option<Transition>> {
    let Some(t) = t else { return Ok(None) };
    let curve = match t.curve.as_str() {
        "instant" | "" => return Ok(None),
        "linear" => Curve::Linear,
        "ease-in" => Curve::EaseIn,
        "ease-out" => Curve::EaseOut,
        "ease-in-out" => Curve::EaseInOut,
        other => bail!("{at}, transition.type : « {other} » inconnu"),
    };
    let over = match t.target.as_str() {
        "time" | "" => Over::Time,
        "volumetric" => Over::Weight,
        "pumped" => Over::Pumped,
        other => bail!("{at}, transition.target : « {other} » inconnu"),
    };
    // Une durée nulle ne laisse aucune rampe chez Gaggimate ; chez nous, 0
    // voudrait dire « toute la phase ».
    if t.duration <= 0.0 {
        warnings.push(format!("{at} : transition de durée nulle, retirée"));
        return Ok(None);
    }
    Ok(Some(Transition {
        curve,
        over,
        length: snap(
            t.duration,
            TRANSITION_LENGTH,
            &format!("{at}, transition.duration"),
            warnings,
        ),
        from_measured: t.adaptive,
    }))
}

fn convert_targets(targets: &[GTarget], at: &str) -> Result<Vec<Exit>> {
    let mut exits = Vec::new();
    for (j, target) in targets.iter().enumerate() {
        let at = format!("{at}, targets[{j}]");
        let measure = match target.measure.as_str() {
            "volumetric" => Measure::Weight,
            "ratio" => Measure::Ratio,
            "pressure" => Measure::Pressure,
            "flow" => Measure::Flow,
            "pumped" => Measure::Pumped,
            other => bail!("{at}, type : « {other} » inconnu"),
        };
        let op = match target.operator.as_str() {
            "gte" => Op::Gte,
            "lte" => Op::Lte,
            other => bail!("{at}, operator : « {other} » refusé (gte ou lte)"),
        };
        // Gaggimate lit une condition au poids de 0 comme absente.
        if measure == Measure::Weight && target.value == 0.0 {
            continue;
        }
        exits.push(Exit {
            measure,
            op,
            value: target.value as f32,
        });
    }
    Ok(exits)
}

fn snap_exit_values(exits: &mut [Exit], at: &str, warnings: &mut Vec<String>) {
    for (j, exit) in exits.iter_mut().enumerate() {
        // Les conditions de pression au-dessus de l'OPV restent telles
        // quelles : la validation les refuse.
        exit.value = snap(
            exit.value as f64,
            exit.measure.range(),
            &format!("{at}, targets[{j}].value"),
            warnings,
        );
    }
}

fn explicit_pressure(phase: &Phase) -> Option<f32> {
    match (phase.pump.control, phase.pump.pressure_bar) {
        (Control::Pressure | Control::Flow, Some(Level::Value(v))) => Some(v),
        _ => None,
    }
}

/// Déduit le `kind` de chaque phase. `brew_marked` dit si Gaggimate marque
/// la phase `brew`.
fn deduce_kinds(phases: &mut [Phase], brew_marked: &[bool]) {
    let n = phases.len();
    let filling_end = phases
        .iter()
        .position(|p| {
            p.exits
                .iter()
                .any(|e| e.measure == Measure::Pressure && e.op == Op::Gte)
        })
        .unwrap_or(0);
    let ramp = (filling_end + 1..n)
        .find(|&i| explicit_pressure(&phases[i]).is_some_and(|p| p >= RAMP_PRESSURE_BAR));
    for i in 0..n {
        phases[i].kind = if i <= filling_end {
            Kind::Filling
        } else if let Some(r) = ramp {
            match i.cmp(&r) {
                std::cmp::Ordering::Less => Kind::Preinfusion,
                std::cmp::Ordering::Equal if r == n - 1 => Kind::Brew,
                std::cmp::Ordering::Equal => Kind::Ramp,
                std::cmp::Ordering::Greater => Kind::Brew,
            }
        } else if brew_marked[i] || phases[i - 1].kind == Kind::Brew {
            Kind::Brew
        } else {
            Kind::Preinfusion
        };
    }
}

fn default_stop_lead(profile: &Profile) -> f32 {
    let ratio = match (profile.target_weight_g(), profile.dose_g) {
        (Some(weight), Some(dose)) if dose > 0.0 => Some(weight as f64 / dose as f64),
        _ => None,
    };
    match ratio {
        Some(r) if r >= LONG_RATIO - 1e-6 => 1.0,
        _ => 0.5,
    }
}

fn truncate_chars(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

/// Convertit un profil Gaggimate (texte JSON) vers notre format, validé.
pub fn convert(text: &str, options: &ImportOptions) -> Result<Converted> {
    let source: Gaggimate = serde_json::from_str(text).context("lecture du profil Gaggimate")?;
    let mut warnings = Vec::new();

    if source.utility {
        bail!("profil utilitaire (utility) : refusé");
    }
    let standard = match source.kind.as_deref() {
        Some("standard") => true,
        Some("pro") | None => false,
        Some(other) => bail!("type : « {other} » inconnu (standard ou pro)"),
    };

    let label = source.label.trim();
    let name = match &options.name {
        Some(name) => name.trim().to_string(),
        None if label.chars().count() > brew::profile::NAME_CHARS.1 => bail!(
            "label de plus de {} caractères : donner --name",
            brew::profile::NAME_CHARS.1
        ),
        None => label.to_string(),
    };

    let temperature = source
        .temperature
        .ok_or_else(|| anyhow!("temperature : absente"))?;
    let dose = options
        .dose
        .or(source.dose)
        .filter(|d| *d > 0.0)
        .map(|d| snap(d, DOSE_G, "dose", &mut warnings));

    let mut phases = Vec::new();
    let mut brew_marked = Vec::new();
    for (i, g) in source.phases.iter().enumerate() {
        let at = format!("phase {} « {} »", i + 1, g.name);
        if g.temperature != 0.0 {
            warnings.push(format!(
                "{at} : température de phase ({}) ignorée, celle du profil s'applique",
                g.temperature
            ));
        }
        if g.valve == 0 {
            warnings.push(format!(
                "{at} : vanne fermée ignorée, phase jouée vanne ouverte"
            ));
        }
        let mut name = g.name.clone();
        if name.chars().count() > PHASE_NAME_CHARS.1 {
            name = truncate_chars(&name, PHASE_NAME_CHARS.1);
            warnings.push(format!("{at} : nom tronqué à « {name} »"));
        }
        let mut exits = convert_targets(&g.targets, &at)?;
        snap_exit_values(&mut exits, &at, &mut warnings);
        phases.push(Phase {
            name,
            kind: Kind::Filling,
            pump: convert_pump(&g.pump, &at, &mut warnings)?,
            transition: convert_transition(&g.transition, &at, &mut warnings)?,
            duration_s: snap(
                g.duration,
                DURATION_S,
                &format!("{at}, duration"),
                &mut warnings,
            ),
            exits,
        });
        brew_marked.push(g.phase == "brew");
    }

    let has_weight = |phases: &[Phase]| {
        phases
            .iter()
            .flat_map(|p| &p.exits)
            .any(|e| matches!(e.measure, Measure::Weight | Measure::Ratio))
    };
    if let Some(weight) = options.weight {
        if has_weight(&phases) {
            warnings.push("--weight ignoré : le profil a déjà une condition au poids".into());
        } else if let Some(last) = phases.last_mut() {
            last.exits.push(Exit {
                measure: Measure::Weight,
                op: Op::Gte,
                value: snap(weight, Measure::Weight.range(), "--weight", &mut warnings),
            });
        }
    }
    if !has_weight(&phases) {
        bail!("aucune condition au poids ni au ratio : donner --weight");
    }

    if standard {
        // Chez Gaggimate, le poids prime sur la durée dans ces phases.
        for phase in &mut phases {
            if phase
                .exits
                .iter()
                .any(|e| matches!(e.measure, Measure::Weight | Measure::Ratio))
            {
                phase.duration_s = STANDARD_PHASE_S as f32;
            }
        }
    }

    deduce_kinds(&mut phases, &brew_marked);

    let mut profile = Profile {
        format: brew::profile::FORMAT,
        name,
        basket: options.basket.clone().unwrap_or_default(),
        dose_g: dose,
        temperature_c: snap(temperature, TEMPERATURE_C, "temperature", &mut warnings),
        stop_lead_g: 0.0,
        phases,
    };
    profile.stop_lead_g = match options.stop_lead {
        Some(lead) => snap(lead, STOP_LEAD_G, "--stop-lead", &mut warnings),
        None => default_stop_lead(&profile),
    };
    profile.validate().map_err(|e| anyhow!("{e}"))?;
    Ok(Converted { profile, warnings })
}

// --- Fichiers -----------------------------------------------------------

/// Nom de fichier du profil : minuscules, espaces en tirets, caractères non
/// sûrs retirés.
pub fn file_stem(name: &str) -> Result<String> {
    let stem: String = name
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect();
    if stem.is_empty() {
        bail!("le nom « {name} » ne donne aucun nom de fichier");
    }
    Ok(stem)
}

pub fn profiles_dir() -> PathBuf {
    paths::repo_root().join("profiles")
}

/// JSON indenté, terminé par un saut de ligne.
pub fn render(profile: &Profile) -> Result<String> {
    let mut text = serde_json::to_string_pretty(profile)?;
    text.push('\n');
    Ok(text)
}

pub fn write_profile(path: &Path, profile: &Profile, force: bool) -> Result<()> {
    use std::io::Write;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("création de {}", parent.display()))?;
    }
    let mut options = std::fs::OpenOptions::new();
    options.write(true);
    if force {
        options.create(true).truncate(true);
    } else {
        options.create_new(true);
    }
    let mut file = options.open(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            anyhow!(
                "le fichier existe déjà : {} (--force pour l'écraser)",
                path.display()
            )
        } else {
            anyhow::Error::new(e).context(format!("écriture de {}", path.display()))
        }
    })?;
    file.write_all(render(profile)?.as_bytes())?;
    Ok(())
}

/// Importe `source` dans `dir` ; rend le texte à afficher.
pub fn import(source: &Path, options: &ImportOptions, force: bool, dir: &Path) -> Result<String> {
    let text = std::fs::read_to_string(source)
        .with_context(|| format!("lecture de {}", source.display()))?;
    let Converted { profile, warnings } = convert(&text, options)?;
    let path = dir.join(format!("{}.json", file_stem(&profile.name)?));
    write_profile(&path, &profile, force)?;
    let mut out = String::new();
    for warning in &warnings {
        out.push_str(&format!("avertissement : {warning}\n"));
    }
    out.push_str(&format!(
        "écrit : {} (à relire avant `profile load`)\n",
        path.display()
    ));
    out.push_str(&summary(&profile));
    Ok(out)
}

pub fn check(file: &Path) -> Result<String> {
    let text =
        std::fs::read_to_string(file).with_context(|| format!("lecture de {}", file.display()))?;
    let profile: Profile = serde_json::from_str(&text)
        .with_context(|| format!("{} : format illisible", file.display()))?;
    profile
        .validate()
        .map_err(|e| anyhow!("{} : {e}", file.display()))?;
    Ok(summary(&profile))
}

pub fn run(action: &ProfileAction) -> Result<String> {
    match action {
        ProfileAction::Import {
            file,
            name,
            dose,
            basket,
            stop_lead,
            weight,
            force,
        } => import(
            file,
            &ImportOptions {
                name: name.clone(),
                dose: *dose,
                basket: basket.clone(),
                stop_lead: *stop_lead,
                weight: *weight,
            },
            *force,
            &profiles_dir(),
        ),
        ProfileAction::Check { file } => check(file),
        _ => bail!("commande qui passe par l'écran"),
    }
}

// --- Résumé -------------------------------------------------------------

/// Nombre à la française, sans zéros inutiles.
fn num(v: f32) -> String {
    format!("{v}").replace('.', ",")
}

fn level_text(level: &Option<Level>) -> Option<String> {
    level.map(|l| match l {
        Level::Hold => "mesure d'entrée".to_string(),
        Level::Value(v) => num(v),
    })
}

fn pump_text(pump: &Pump) -> String {
    let setpoint = |l: &Option<Level>, unit: &str| {
        level_text(l).map_or(String::new(), |t| format!("{t} {unit}"))
    };
    let limit = |l: &Option<Level>, unit: &str| {
        level_text(l).map_or(String::new(), |t| format!(", ≤ {t} {unit}"))
    };
    match pump.control {
        Control::Off => "pompe arrêtée".to_string(),
        Control::Pressure => format!(
            "pression {}{}",
            setpoint(&pump.pressure_bar, "bar"),
            limit(&pump.flow_ml_s, "ml/s")
        ),
        Control::Flow => format!(
            "débit {}{}",
            setpoint(&pump.flow_ml_s, "ml/s"),
            limit(&pump.pressure_bar, "bar")
        ),
    }
}

fn exit_text(exit: &Exit) -> String {
    let (name, unit) = match exit.measure {
        Measure::Weight => ("poids", " g"),
        Measure::Ratio => ("ratio", ""),
        Measure::Pressure => ("pression", " bar"),
        Measure::Flow => ("débit", " ml/s"),
        Measure::Pumped => ("pompé", " ml"),
    };
    let op = match exit.op {
        Op::Gte => "≥",
        Op::Lte => "≤",
    };
    format!("{name} {op} {}{unit}", num(exit.value))
}

fn kind_text(kind: Kind) -> &'static str {
    match kind {
        Kind::Filling => "filling",
        Kind::Preinfusion => "preinfusion",
        Kind::Ramp => "ramp",
        Kind::Brew => "brew",
    }
}

pub fn summary(profile: &Profile) -> String {
    let mut out = format!("profil « {} »", profile.name);
    if let Some(target) = profile.target_weight_g() {
        out.push_str(&format!(" · poids cible {} g", num(target)));
    }
    if let Some(dose) = profile.dose_g {
        out.push_str(&format!(" · dose {} g", num(dose)));
    }
    if !profile.basket.is_empty() {
        out.push_str(&format!(" · {}", profile.basket));
    }
    out.push_str(&format!(
        " · {} °C · anticipation {} g\n",
        num(profile.temperature_c),
        num(profile.stop_lead_g)
    ));
    for (i, phase) in profile.phases.iter().enumerate() {
        let mut ends: Vec<String> = phase.exits.iter().map(exit_text).collect();
        ends.push(format!("{} s", num(phase.duration_s)));
        out.push_str(&format!(
            "  {}. {} [{}] {}",
            i + 1,
            phase.name,
            kind_text(phase.kind),
            pump_text(&phase.pump)
        ));
        if let Some(t) = &phase.transition {
            out.push_str(&format!(
                " → en {} {}",
                num(t.length),
                match t.over {
                    Over::Time => "s",
                    Over::Weight => "g",
                    Over::Pumped => "ml",
                }
            ));
        }
        out.push_str(&format!(" · fin : {}\n", ends.join(" · ")));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn target(kind: &str, value: f64) -> Value {
        json!({"type": kind, "operator": "gte", "value": value})
    }

    fn phase(name: &str, marker: &str, pump: Value, targets: Vec<Value>) -> Value {
        json!({
            "name": name, "phase": marker, "valve": 1, "duration": 20,
            "temperature": 0, "pump": pump, "targets": targets,
        })
    }

    fn pressure(bar: f64, flow: f64) -> Value {
        json!({"target": "pressure", "pressure": bar, "flow": flow})
    }

    fn flow(ml_s: f64, bar: f64) -> Value {
        json!({"target": "flow", "pressure": bar, "flow": ml_s})
    }

    fn profile(label: &str, phases: Vec<Value>) -> Value {
        json!({
            "label": label, "type": "pro", "description": "x", "temperature": 93,
            "dose": 18, "utility": false, "id": "abc", "favorite": true,
            "phases": phases,
        })
    }

    fn conv(value: &Value, options: &ImportOptions) -> Result<Converted> {
        convert(&value.to_string(), options)
    }

    fn kinds(c: &Converted) -> Vec<(String, Kind)> {
        c.profile
            .phases
            .iter()
            .map(|p| (p.name.clone(), p.kind))
            .collect()
    }

    fn classic() -> Value {
        profile(
            "Classic",
            vec![
                phase("Stabilize", "preinfusion", json!(0), vec![]),
                phase(
                    "Fill Headspace",
                    "preinfusion",
                    flow(6.0, 0.0),
                    vec![target("pressure", 0.8), target("volumetric", 4.4)],
                ),
                phase("Start Saturate", "preinfusion", flow(2.0, 3.0), vec![]),
                phase("Stabilize Saturate", "preinfusion", json!(0), vec![]),
                phase("Extraction Start", "brew", pressure(9.0, 0.0), vec![]),
                phase("Stabilize Extraction", "brew", json!(0), vec![]),
                phase(
                    "Extraction",
                    "brew",
                    pressure(9.0, 0.0),
                    vec![target("volumetric", 36.0)],
                ),
            ],
        )
    }

    fn adaptive() -> Value {
        let weight = || vec![target("volumetric", 36.0)];
        let mut pressurize = phase("Pressurize", "brew", pressure(11.0, 0.0), weight());
        pressurize["transition"] =
            json!({"type": "ease-out", "target": "time", "duration": 3, "adaptive": true});
        profile(
            "Adaptive v3",
            vec![
                phase("Prefill", "preinfusion", flow(8.0, 0.0), weight()),
                phase(
                    "Fill",
                    "preinfusion",
                    flow(4.0, 0.0),
                    vec![target("pressure", 1.0), target("volumetric", 36.0)],
                ),
                phase("Compressing", "preinfusion", flow(3.0, 0.0), weight()),
                phase("Dripping", "preinfusion", pressure(0.1, 0.0), weight()),
                pressurize,
                phase("Extraction", "brew", pressure(9.0, 0.0), weight()),
            ],
        )
    }

    fn dark_and_steady() -> Value {
        let mut ramp = phase("Ramp to 9 bar", "brew", pressure(9.0, 0.0), vec![]);
        ramp["transition"] =
            json!({"type": "ease-in-out", "target": "time", "duration": 4, "adaptive": false});
        profile(
            "Dark & Steady",
            vec![
                phase("Stabilize", "preinfusion", json!(0), vec![]),
                phase(
                    "Fill",
                    "preinfusion",
                    flow(5.0, 0.0),
                    vec![target("pressure", 0.5)],
                ),
                phase("Saturate 3 bar", "preinfusion", pressure(3.0, 0.0), vec![]),
                ramp,
                phase(
                    "Decline 9-6 bar",
                    "brew",
                    pressure(6.0, 0.0),
                    vec![target("ratio", 2.0)],
                ),
            ],
        )
    }

    fn cremina() -> Value {
        profile(
            "Cremina",
            vec![
                phase("preinfusion start", "preinfusion", flow(6.0, 0.0), vec![]),
                phase(
                    "preinfusion",
                    "preinfusion",
                    flow(4.0, 2.0),
                    vec![target("pressure", 1.0)],
                ),
                phase("soak", "preinfusion", json!(0), vec![]),
                phase("ramp", "brew", pressure(8.0, 0.0), vec![]),
                phase(
                    "ramp-down",
                    "brew",
                    pressure(5.0, 0.0),
                    vec![target("volumetric", 40.0)],
                ),
            ],
        )
    }

    fn names(c: &Converted, kind: Kind) -> Vec<&str> {
        c.profile
            .phases
            .iter()
            .filter(|p| p.kind == kind)
            .map(|p| p.name.as_str())
            .collect()
    }

    #[test]
    fn kinds_of_classic() {
        let c = conv(&classic(), &ImportOptions::default()).unwrap();
        assert_eq!(names(&c, Kind::Filling), ["Stabilize", "Fill Headspace"]);
        assert_eq!(
            names(&c, Kind::Preinfusion),
            ["Start Saturate", "Stabilize Saturate"]
        );
        assert_eq!(names(&c, Kind::Ramp), ["Extraction Start"]);
        assert_eq!(
            names(&c, Kind::Brew),
            ["Stabilize Extraction", "Extraction"]
        );
        assert_eq!(c.profile.target_weight_g(), Some(36.0));
        assert_eq!(c.profile.name, "Classic");
        assert_eq!(c.profile.temperature_c, 93.0);
        assert_eq!(c.profile.dose_g, Some(18.0));
        // La pompe arrêtée ne porte ni consigne ni limite.
        assert_eq!(c.profile.phases[0].pump.control, Control::Off);
    }

    #[test]
    fn kinds_of_adaptive() {
        let c = conv(&adaptive(), &ImportOptions::default()).unwrap();
        assert_eq!(names(&c, Kind::Filling), ["Prefill", "Fill"]);
        assert_eq!(names(&c, Kind::Preinfusion), ["Compressing", "Dripping"]);
        assert_eq!(names(&c, Kind::Ramp), ["Pressurize"]);
        assert_eq!(names(&c, Kind::Brew), ["Extraction"]);
        // 11 bar ramenés à 10, et la transition adaptative est reprise.
        let pressurize = &c.profile.phases[4];
        assert_eq!(pressurize.pump.pressure_bar, Some(Level::Value(10.0)));
        let t = pressurize.transition.as_ref().unwrap();
        assert_eq!(
            (t.curve, t.over, t.length, t.from_measured),
            (Curve::EaseOut, Over::Time, 3.0, true)
        );
        assert!(
            c.warnings
                .iter()
                .any(|w| w.contains("Pressurize") && w.contains("OPV"))
        );
    }

    #[test]
    fn kinds_of_dark_and_steady() {
        let c = conv(&dark_and_steady(), &ImportOptions::default()).unwrap();
        assert_eq!(names(&c, Kind::Filling), ["Stabilize", "Fill"]);
        assert_eq!(names(&c, Kind::Preinfusion), ["Saturate 3 bar"]);
        assert_eq!(names(&c, Kind::Ramp), ["Ramp to 9 bar"]);
        assert_eq!(names(&c, Kind::Brew), ["Decline 9-6 bar"]);
        let t = c.profile.phases[3].transition.as_ref().unwrap();
        assert_eq!(t.curve, Curve::EaseInOut);
        // Ratio 2 × dose 18 g.
        assert_eq!(c.profile.target_weight_g(), Some(36.0));
    }

    #[test]
    fn kinds_of_cremina() {
        let c = conv(&cremina(), &ImportOptions::default()).unwrap();
        assert_eq!(
            names(&c, Kind::Filling),
            ["preinfusion start", "preinfusion"]
        );
        assert_eq!(names(&c, Kind::Preinfusion), ["soak"]);
        assert_eq!(names(&c, Kind::Ramp), ["ramp"]);
        assert_eq!(names(&c, Kind::Brew), ["ramp-down"]);
        // Limite de pression de 2 bar en mode débit.
        assert_eq!(
            c.profile.phases[1].pump.pressure_bar,
            Some(Level::Value(2.0))
        );
    }

    #[test]
    fn without_a_six_bar_phase_the_gaggimate_marker_decides() {
        let v = profile(
            "Douce",
            vec![
                phase(
                    "Fill",
                    "preinfusion",
                    flow(4.0, 0.0),
                    vec![target("pressure", 0.8)],
                ),
                phase("Soak", "preinfusion", pressure(3.0, 0.0), vec![]),
                phase("Pull", "brew", pressure(5.0, 0.0), vec![]),
                phase(
                    "Late",
                    "preinfusion",
                    pressure(4.0, 0.0),
                    vec![target("volumetric", 36.0)],
                ),
            ],
        );
        let c = conv(&v, &ImportOptions::default()).unwrap();
        assert_eq!(
            kinds(&c).into_iter().map(|(_, k)| k).collect::<Vec<_>>(),
            [Kind::Filling, Kind::Preinfusion, Kind::Brew, Kind::Brew]
        );
    }

    #[test]
    fn without_a_pressure_exit_the_first_phase_alone_fills() {
        let v = profile(
            "Sans seuil",
            vec![
                phase("A", "preinfusion", flow(4.0, 0.0), vec![]),
                phase("B", "preinfusion", flow(2.0, 0.0), vec![]),
                phase(
                    "C",
                    "brew",
                    pressure(9.0, 0.0),
                    vec![target("volumetric", 36.0)],
                ),
            ],
        );
        let c = conv(&v, &ImportOptions::default()).unwrap();
        assert_eq!(names(&c, Kind::Filling), ["A"]);
        assert_eq!(names(&c, Kind::Preinfusion), ["B"]);
        // La dernière phase est la montée : elle devient `brew`.
        assert_eq!(names(&c, Kind::Brew), ["C"]);
    }

    #[test]
    fn ignored_phase_fields_warn() {
        let mut v = classic();
        v["phases"][2]["temperature"] = json!(95);
        v["phases"][3]["valve"] = json!(0);
        let c = conv(&v, &ImportOptions::default()).unwrap();
        assert!(
            c.warnings
                .iter()
                .any(|w| w.contains("Start Saturate") && w.contains("température"))
        );
        assert!(
            c.warnings
                .iter()
                .any(|w| w.contains("Stabilize Saturate") && w.contains("vanne"))
        );
    }

    #[test]
    fn utility_profiles_are_refused() {
        let mut v = classic();
        v["utility"] = json!(true);
        assert!(
            conv(&v, &ImportOptions::default())
                .unwrap_err()
                .to_string()
                .contains("utility")
        );
    }

    #[test]
    fn fixed_pump_percentages() {
        let mut v = classic();
        v["phases"][2]["pump"] = json!(40);
        let e = conv(&v, &ImportOptions::default()).unwrap_err().to_string();
        assert!(
            e.contains("phase 3") && e.contains("pump") && e.contains("40"),
            "{e}"
        );
        // 0 : pompe arrêtée (déjà le cas de Stabilize).
        assert_eq!(
            conv(&classic(), &ImportOptions::default())
                .unwrap()
                .profile
                .phases[0]
                .pump
                .control,
            Control::Off
        );
    }

    #[test]
    fn zero_volumetric_target_is_dropped() {
        let mut v = classic();
        v["phases"][1]["targets"] = json!([target("pressure", 0.8), target("volumetric", 0.0)]);
        let c = conv(&v, &ImportOptions::default()).unwrap();
        assert_eq!(c.profile.phases[1].exits.len(), 1);
    }

    #[test]
    fn unknown_target_type_and_operator_are_refused() {
        let mut v = classic();
        v["phases"][1]["targets"] = json!([target("temperature", 90.0)]);
        let e = conv(&v, &ImportOptions::default()).unwrap_err().to_string();
        assert!(e.contains("phase 2") && e.contains("temperature"), "{e}");
        let mut v = classic();
        v["phases"][1]["targets"] = json!([{"type": "pressure", "operator": "eq", "value": 1}]);
        let e = conv(&v, &ImportOptions::default()).unwrap_err().to_string();
        assert!(e.contains("phase 2") && e.contains("operator"), "{e}");
    }

    #[test]
    fn operators_and_conditions_are_converted() {
        let mut v = classic();
        v["phases"][2]["targets"] = json!([
            {"type": "flow", "operator": "lte", "value": 1.0},
            {"type": "pumped", "operator": "gte", "value": 12.5},
        ]);
        let c = conv(&v, &ImportOptions::default()).unwrap();
        let exits = &c.profile.phases[2].exits;
        assert_eq!((exits[0].measure, exits[0].op), (Measure::Flow, Op::Lte));
        assert_eq!(
            (exits[1].measure, exits[1].op, exits[1].value),
            (Measure::Pumped, Op::Gte, 12.5)
        );
    }

    #[test]
    fn standard_type_gives_weight_phases_the_maximum_duration() {
        let mut v = classic();
        v["type"] = json!("standard");
        let c = conv(&v, &ImportOptions::default()).unwrap();
        let durations: Vec<f32> = c.profile.phases.iter().map(|p| p.duration_s).collect();
        // Fill Headspace (4,4 g) et Extraction (36 g) portent un poids.
        assert_eq!(durations, [20.0, 300.0, 20.0, 20.0, 20.0, 20.0, 300.0]);
    }

    #[test]
    fn missing_weight_needs_the_option() {
        let mut v = classic();
        v["phases"][6]["targets"] = json!([]);
        v["phases"][1]["targets"] = json!([target("pressure", 0.8)]);
        let e = conv(&v, &ImportOptions::default()).unwrap_err().to_string();
        assert!(e.contains("--weight"), "{e}");
        let options = ImportOptions {
            weight: Some(38.0),
            ..Default::default()
        };
        let c = conv(&v, &options).unwrap();
        let last = c.profile.phases.last().unwrap();
        assert_eq!(last.exits.len(), 1);
        assert_eq!(
            (last.exits[0].measure, last.exits[0].value),
            (Measure::Weight, 38.0)
        );
        assert_eq!(c.profile.target_weight_g(), Some(38.0));
    }

    #[test]
    fn weight_option_is_ignored_when_the_profile_has_a_weight() {
        let options = ImportOptions {
            weight: Some(50.0),
            ..Default::default()
        };
        let c = conv(&classic(), &options).unwrap();
        assert_eq!(c.profile.target_weight_g(), Some(36.0));
        assert!(c.warnings.iter().any(|w| w.contains("--weight")));
    }

    #[test]
    fn ratio_needs_a_dose() {
        let mut v = dark_and_steady();
        v.as_object_mut().unwrap().remove("dose");
        let e = conv(&v, &ImportOptions::default()).unwrap_err().to_string();
        assert!(e.contains("phase 5") && e.contains("dose_g"), "{e}");
        let options = ImportOptions {
            dose: Some(16.0),
            ..Default::default()
        };
        let c = conv(&v, &options).unwrap();
        assert_eq!(c.profile.dose_g, Some(16.0));
        assert_eq!(c.profile.target_weight_g(), Some(32.0));
    }

    #[test]
    fn long_phase_names_are_truncated() {
        let mut v = classic();
        v["phases"][2]["name"] = json!("Une phase au nom beaucoup trop long");
        let c = conv(&v, &ImportOptions::default()).unwrap();
        assert_eq!(c.profile.phases[2].name.chars().count(), 24);
        assert!(c.warnings.iter().any(|w| w.contains("tronqué")));
    }

    #[test]
    fn pressures_above_the_opv_are_brought_back() {
        let mut v = classic();
        v["phases"][4]["pump"] = pressure(12.0, 0.0);
        v["phases"][2]["pump"] = flow(2.0, 11.0);
        let c = conv(&v, &ImportOptions::default()).unwrap();
        assert_eq!(
            c.profile.phases[4].pump.pressure_bar,
            Some(Level::Value(10.0))
        );
        assert_eq!(
            c.profile.phases[2].pump.pressure_bar,
            Some(Level::Value(10.0))
        );
        assert_eq!(c.warnings.iter().filter(|w| w.contains("OPV")).count(), 2);
    }

    #[test]
    fn pressure_condition_above_the_opv_is_refused() {
        let mut v = classic();
        v["phases"][3]["targets"] = json!([target("pressure", 10.5)]);
        let e = conv(&v, &ImportOptions::default()).unwrap_err().to_string();
        assert!(e.contains("phase 4") && e.contains("OPV"), "{e}");
    }

    #[test]
    fn out_of_range_values_name_the_phase_and_field() {
        let mut v = classic();
        v["phases"][2]["pump"] = flow(20.0, 0.0);
        let e = conv(&v, &ImportOptions::default()).unwrap_err().to_string();
        assert!(e.contains("phase 3") && e.contains("pump.flow_ml_s"), "{e}");
        let mut v = classic();
        v["phases"][2]["duration"] = json!(400);
        let e = conv(&v, &ImportOptions::default()).unwrap_err().to_string();
        assert!(e.contains("phase 3") && e.contains("duration_s"), "{e}");
    }

    #[test]
    fn pump_objects_are_converted() {
        let mut v = classic();
        v["phases"][2]["pump"] = flow(-1.0, -1.0);
        v["phases"][4]["pump"] = pressure(9.0, 3.5);
        v["phases"][6]["pump"] = pressure(-1.0, 0.0);
        let c = conv(&v, &ImportOptions::default()).unwrap();
        let hold = &c.profile.phases[2].pump;
        assert_eq!(
            (hold.flow_ml_s, hold.pressure_bar),
            (Some(Level::Hold), Some(Level::Hold))
        );
        let limited = &c.profile.phases[4].pump;
        assert_eq!(limited.flow_ml_s, Some(Level::Value(3.5)));
        let hold_setpoint = &c.profile.phases[6].pump;
        assert_eq!(
            (
                hold_setpoint.control,
                hold_setpoint.pressure_bar,
                hold_setpoint.flow_ml_s
            ),
            (Control::Pressure, Some(Level::Hold), None)
        );
        // Limite de pression à 0 : absente.
        assert_eq!(c.profile.phases[1].pump.pressure_bar, None);
    }

    #[test]
    fn transitions_are_converted() {
        let mut v = classic();
        for (i, (kind, target)) in [
            ("linear", "volumetric"),
            ("ease-in", "pumped"),
            ("instant", "time"),
        ]
        .into_iter()
        .enumerate()
        {
            v["phases"][2 + i]["transition"] =
                json!({"type": kind, "target": target, "duration": 2.5, "adaptive": i == 1});
        }
        let c = conv(&v, &ImportOptions::default()).unwrap();
        let t = |i: usize| c.profile.phases[i].transition.clone();
        let (a, b) = (t(2).unwrap(), t(3).unwrap());
        assert_eq!(
            (a.curve, a.over, a.from_measured),
            (Curve::Linear, Over::Weight, false)
        );
        assert_eq!(
            (b.curve, b.over, b.from_measured),
            (Curve::EaseIn, Over::Pumped, true)
        );
        assert_eq!(t(4), None);
    }

    #[test]
    fn flow_above_the_pump_ceiling_warns() {
        let mut v = classic();
        v["phases"][2]["pump"] = flow(10.0, 0.0);
        v["phases"][4]["pump"] = flow(9.0, 9.0);
        let c = conv(&v, &ImportOptions::default()).unwrap();
        let warnings: Vec<_> = c
            .warnings
            .iter()
            .filter(|w| w.contains("plafond"))
            .collect();
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("phase 3"));
    }

    #[test]
    fn name_comes_from_label_or_option() {
        let long = profile(
            "Un label vraiment trop long",
            classic()["phases"].as_array().unwrap().clone(),
        );
        let e = conv(&long, &ImportOptions::default())
            .unwrap_err()
            .to_string();
        assert!(e.contains("--name"), "{e}");
        let options = ImportOptions {
            name: Some("long".into()),
            ..Default::default()
        };
        assert_eq!(conv(&long, &options).unwrap().profile.name, "long");
        let options = ImportOptions {
            name: Some("x".repeat(21)),
            ..Default::default()
        };
        assert!(
            conv(&long, &options)
                .unwrap_err()
                .to_string()
                .contains("name")
        );
    }

    #[test]
    fn recipe_options_replace_the_file_values() {
        let options = ImportOptions {
            dose: Some(17.5),
            basket: Some("VST 18".into()),
            stop_lead: Some(2.0),
            ..Default::default()
        };
        let c = conv(&classic(), &options).unwrap();
        assert_eq!(
            (
                c.profile.dose_g,
                c.profile.basket.as_str(),
                c.profile.stop_lead_g
            ),
            (Some(17.5), "VST 18", 2.0)
        );
    }

    #[test]
    fn default_stop_lead_follows_the_ratio() {
        // 36 g pour 18 g : ratio 2.
        assert_eq!(
            conv(&classic(), &ImportOptions::default())
                .unwrap()
                .profile
                .stop_lead_g,
            0.5
        );
        // 36 g pour 12 g : ratio 3.
        let options = ImportOptions {
            dose: Some(12.0),
            ..Default::default()
        };
        assert_eq!(conv(&classic(), &options).unwrap().profile.stop_lead_g, 1.0);
        // Ratio condition 3 : ratio 3 aussi.
        let mut v = dark_and_steady();
        v["phases"][4]["targets"] = json!([target("ratio", 3.0)]);
        assert_eq!(
            conv(&v, &ImportOptions::default())
                .unwrap()
                .profile
                .stop_lead_g,
            1.0
        );
        // Pas de dose : ratio indéterminable.
        let mut v = classic();
        v.as_object_mut().unwrap().remove("dose");
        assert_eq!(
            conv(&v, &ImportOptions::default())
                .unwrap()
                .profile
                .stop_lead_g,
            0.5
        );
    }

    #[test]
    fn file_names_are_safe() {
        assert_eq!(file_stem("Dark & Steady").unwrap(), "dark--steady");
        assert_eq!(file_stem("single espresso").unwrap(), "single-espresso");
        assert_eq!(file_stem("../x/y").unwrap(), "xy");
        assert!(file_stem("///").is_err());
    }

    #[test]
    fn import_writes_the_file_and_refuses_to_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("classic.json");
        std::fs::write(&source, classic().to_string()).unwrap();
        let out_dir = dir.path().join("profiles");
        let out = import_to(&source, &out_dir, false).unwrap();
        assert!(out.contains("avertissement") || out.contains("écrit"));
        let written = out_dir.join("classic.json");
        let text = std::fs::read_to_string(&written).unwrap();
        assert!(text.ends_with("}\n") && text.contains("\n  \"format\": 1,"));
        assert!(text.find("\"name\"").unwrap() < text.find("\"dose_g\"").unwrap());
        assert!(
            import_to(&source, &out_dir, false)
                .unwrap_err()
                .to_string()
                .contains("--force")
        );
        import_to(&source, &out_dir, true).unwrap();
        // Le fichier écrit passe `check`.
        assert!(check(&written).unwrap().contains("Classic"));
    }

    fn import_to(source: &Path, dir: &Path, force: bool) -> Result<String> {
        super::import(source, &ImportOptions::default(), force, dir)
    }

    fn repo_profile(name: &str) -> PathBuf {
        profiles_dir().join(name)
    }

    #[test]
    fn repository_profiles_are_valid_and_canonical() {
        for name in ["single-espresso.json", "turbo-shot.json"] {
            let path = repo_profile(name);
            check(&path).unwrap_or_else(|e| panic!("{e}"));
            let text = std::fs::read_to_string(&path).unwrap();
            let profile: Profile = serde_json::from_str(&text).unwrap();
            assert_eq!(
                render(&profile).unwrap(),
                text,
                "{name} n'est pas au format canonique"
            );
        }
    }

    #[test]
    fn single_espresso_is_the_default_profile() {
        let text = std::fs::read_to_string(repo_profile("single-espresso.json")).unwrap();
        let profile: Profile = serde_json::from_str(&text).unwrap();
        assert_eq!(profile, brew::default_profile());
    }

    #[test]
    fn turbo_shot_follows_the_table() {
        let text = std::fs::read_to_string(repo_profile("turbo-shot.json")).unwrap();
        let p: Profile = serde_json::from_str(&text).unwrap();
        assert_eq!(
            (p.name.as_str(), p.basket.as_str()),
            ("turbo shot", "58mm to 49mm step down")
        );
        assert_eq!(
            (p.dose_g, p.temperature_c, p.stop_lead_g),
            (Some(10.0), 88.0, 4.0)
        );
        assert_eq!(p.target_weight_g(), Some(30.0));
        assert_eq!(p.phases.len(), 4);
        assert_eq!(p.phases[1].exits[0].measure, Measure::Weight);
        assert_eq!(p.phases[1].duration_s, 4.0);
        assert_eq!(p.phases[2].pump.pressure_bar, Some(Level::Value(6.0)));
        assert_eq!(p.phases[3].pump.pressure_bar, Some(Level::Value(6.0)));
    }

    #[test]
    fn check_reports_the_faulty_field() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bad.json");
        let mut p = brew::default_profile();
        p.phases[1].duration_s = 400.0;
        std::fs::write(&path, render(&p).unwrap()).unwrap();
        let e = check(&path).unwrap_err().to_string();
        assert!(e.contains("phase 2") && e.contains("duration_s"), "{e}");
        std::fs::write(&path, "{\"format\": 1}").unwrap();
        assert!(check(&path).is_err());
    }

    #[test]
    fn check_summary_lists_the_phases() {
        let out = check(&repo_profile("single-espresso.json")).unwrap();
        assert!(out.contains("poids cible 20 g"), "{out}");
        assert!(
            out.contains("2. pré-infusion [preinfusion] débit 2,8 ml/s, ≤ 2,75 bar"),
            "{out}"
        );
        assert!(
            out.contains("3. montée [ramp]") && out.contains("→ en 2,5 s"),
            "{out}"
        );
        assert!(out.contains("fin : pression ≥ 0,8 bar · 10 s"), "{out}");
    }
}
