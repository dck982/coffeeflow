//! Conversion d'une capture HF en export JSON d'une infusion Gaggimate, le
//! format de leur historique, que lisent leur interface et les sites qui le
//! reprennent (mybrewfolio.com). Écrit d'après la description du format :
//! grandeurs en unités, phases, et notes de la recette.

use anyhow::Result;
use serde_json::{Value, json};

use crate::capture::{
    PRESSURE_VALID, Recipe, SCALE_PRESENT, Version, checked, num, pump_stopped, segment_of,
    v4_goals, weight_flow,
};

/// Version du journal de Gaggimate dont l'export reprend les champs.
const VERSION: u8 = 8;
/// Les 14 champs d'un échantillon sont présents.
const FIELDS_ALL: u32 = 0x3FFF;
/// Pas nominal : celui de la capture ; `t` est le temps écoulé réel.
const SAMPLE_INTERVAL_MS: u16 = 100;
/// Transitions de phase gardées au plus, comme dans le journal.
const MAX_TRANSITIONS: usize = 12;

// Bits de `si` (état du système).
const SI_SHOT_STARTED_VOLUMETRIC: u16 = 0x0001;
const SI_CURRENTLY_VOLUMETRIC: u16 = 0x0002;
const SI_BLUETOOTH_SCALE_CONNECTED: u16 = 0x0004;
const SI_VOLUMETRIC_AVAILABLE: u16 = 0x0008;
const SI_EXTENDED_RECORDING: u16 = 0x0010;
const SI_PROCESS_IS_BREW: u16 = 0x0020;
const SI_TARGET_IS_VOLUMETRIC: u16 = 0x0040;
const SI_PHASE_HAS_VOLUMETRIC: u16 = 0x0080;
const SI_ACTIVE_SCALE_CONNECTED: u16 = 0x0100;

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

struct Transition {
    sample_index: u16,
    phase: u8,
    name: String,
}

/// Une ligne de l'historique, en unités (°C, bar, ml/s, g/s, g, ml).
struct Row {
    t_ms: u32,
    tt: f64,
    ct: f64,
    tp: f64,
    cp: f64,
    fl: f64,
    tf: f64,
    pf: f64,
    vf: f64,
    v: f64,
    si: u16,
    wp: f64,
    phase: u8,
}

/// Infusion mise aux grandeurs de Gaggimate. La résistance de la galette
/// (`pr`) reste à 0 : Gaggimate y met la sortie de son modèle de régulation,
/// dans une unité qui n'est pas nos bar·s/g. Le poids estimé (`ev`) est le
/// poids de la balance. Les raisons de fin de phase sont inconnues.
struct Shot {
    name: String,
    start_epoch: u32,
    duration_ms: u32,
    final_weight: f64,
    dose: Option<f64>,
    brew_temperature: f64,
    transitions: Vec<Transition>,
    rows: Vec<Row>,
}

fn build(capture: &Value) -> Result<Shot> {
    let (version, samples) = checked(capture)?;
    let n = samples.len();
    let t0 = num(&samples[0], "t_ms").unwrap_or(0.0);
    let weight0 = num(&samples[0], "weight_g").unwrap_or(0.0);
    let volume0 = num(&samples[0], "volume_ml").unwrap_or(0.0);
    let brew_temperature = capture
        .pointer(match version {
            Version::V3 => "/profile/heating/brew_temperature_c",
            Version::V4 { .. } => "/profile/temperature_c",
        })
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let (pressure_goal, flow_goal) = match version {
        Version::V4 { .. } => v4_goals(capture, samples),
        Version::V3 => (
            samples
                .iter()
                .map(|s| num(s, "pressure_setpoint_bar").unwrap_or(0.0))
                .collect(),
            vec![0.0; n],
        ),
    };
    let times: Vec<f64> = samples
        .iter()
        .map(|s| num(s, "t_ms").unwrap_or(t0))
        .collect();
    let scale_present =
        |s: &Value| s.get("flags").and_then(Value::as_u64).unwrap_or(0) & SCALE_PRESENT != 0;
    let weights: Vec<Option<f64>> = samples
        .iter()
        .map(|s| scale_present(s).then(|| num(s, "weight_g").unwrap_or(0.0) - weight0))
        .collect();
    let by_weight = weight_flow(&times, &weights);

    // Une transition par entrée dans une phase ; les gouttes restent dans la
    // dernière, comme l'enregistrement prolongé de Gaggimate.
    let phase_names: Vec<String> = match version {
        Version::V4 { .. } => capture
            .pointer("/profile/phases")
            .and_then(Value::as_array)
            .map(|phases| {
                phases
                    .iter()
                    .map(|p| {
                        p.get("name")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string()
                    })
                    .collect()
            })
            .unwrap_or_default(),
        Version::V3 => ["remplissage", "pré-infusion", "infusion"]
            .map(String::from)
            .to_vec(),
    };
    let phase_count = phase_names.len() as u32;
    let mut transitions: Vec<Transition> = Vec::new();
    let mut current: Option<u32> = None;
    let mut rows = Vec::with_capacity(n);
    for (i, s) in samples.iter().enumerate() {
        let segment = segment_of(version, s).filter(|seg| *seg <= phase_count);
        if let Some(segment) = segment {
            if current != Some(segment) && transitions.len() < MAX_TRANSITIONS {
                let phase = segment - 1;
                let name = phase_names
                    .get(phase as usize)
                    .filter(|name| !name.is_empty())
                    .cloned()
                    .unwrap_or_else(|| format!("Phase {segment}"));
                transitions.push(Transition {
                    sample_index: i.min(u16::MAX as usize) as u16,
                    phase: phase as u8,
                    name,
                });
            }
            current = Some(segment);
        }
        let flags = s.get("flags").and_then(Value::as_u64).unwrap_or(0);
        let pressure = if flags & PRESSURE_VALID != 0 {
            num(s, "pressure_bar").unwrap_or(0.0)
        } else {
            0.0
        };
        let flow = if pump_stopped(s) {
            0.0
        } else {
            num(s, "flow_ml_s").unwrap_or(0.0)
        };
        let mut si = SI_PROCESS_IS_BREW;
        // Après la dernière phase (gouttes) : l'enregistrement prolongé de
        // Gaggimate, que les lecteurs excluent de l'infusion.
        if current.is_some() && segment.is_none() {
            si |= SI_EXTENDED_RECORDING;
        }
        if weights[i].is_some() {
            // Pas d'infusion sans balance, et l'arrêt se fait au poids.
            si |= SI_ACTIVE_SCALE_CONNECTED
                | SI_VOLUMETRIC_AVAILABLE
                | SI_SHOT_STARTED_VOLUMETRIC
                | SI_CURRENTLY_VOLUMETRIC
                | SI_TARGET_IS_VOLUMETRIC;
        }
        rows.push(Row {
            t_ms: (times[i] - t0).max(0.0).round() as u32,
            tt: brew_temperature,
            ct: num(s, "boiler_temperature_c").unwrap_or(0.0),
            tp: pressure_goal[i],
            cp: pressure,
            fl: flow,
            tf: flow_goal[i],
            pf: num(s, "cup_flow_g_s").unwrap_or(0.0),
            vf: by_weight[i],
            v: weights[i].unwrap_or(0.0).max(0.0),
            si,
            wp: (num(s, "volume_ml").unwrap_or(0.0) - volume0).max(0.0),
            phase: current.map_or(0, |segment| (segment - 1) as u8),
        });
    }

    let started = capture
        .get("started_at_unix_s")
        .and_then(Value::as_i64)
        .unwrap_or(0);
    // `t_ms` compte depuis le départ de la capture.
    let start_epoch = if started > 0 {
        (started + (t0 / 1000.0).round() as i64).max(0) as u32
    } else {
        0
    };
    Ok(Shot {
        name: capture
            .pointer("/profile/name")
            .and_then(Value::as_str)
            .unwrap_or("coffeeflow")
            .to_string(),
        start_epoch,
        duration_ms: rows.last().map_or(0, |r| r.t_ms),
        final_weight: weights.iter().flatten().fold(0.0f64, |a, &w| a.max(w)),
        dose: capture
            .pointer("/profile/dose_g")
            .and_then(Value::as_f64)
            .filter(|d| *d > 0.0),
        brew_temperature,
        transitions,
        rows,
    })
}

fn system_info(raw: u16) -> Value {
    json!({
        "raw": raw,
        "shotStartedVolumetric": raw & SI_SHOT_STARTED_VOLUMETRIC != 0,
        "currentlyVolumetric": raw & SI_CURRENTLY_VOLUMETRIC != 0,
        "bluetoothScaleConnected": raw & SI_BLUETOOTH_SCALE_CONNECTED != 0,
        "volumetricAvailable": raw & SI_VOLUMETRIC_AVAILABLE != 0,
        "extendedRecording": raw & SI_EXTENDED_RECORDING != 0,
        "processIsBrew": raw & SI_PROCESS_IS_BREW != 0,
        "targetIsVolumetric": raw & SI_TARGET_IS_VOLUMETRIC != 0,
        "phaseHasVolumetric": raw & SI_PHASE_HAS_VOLUMETRIC != 0,
        "activeScaleConnected": raw & SI_ACTIVE_SCALE_CONNECTED != 0,
    })
}

/// Nombre en texte, sans zéros inutiles, comme les notes de Gaggimate.
fn text_number(value: f64, digits: usize) -> String {
    let text = format!("{value:.digits$}");
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        text
    }
}

/// Convertit une capture `brew` en export JSON d'une infusion Gaggimate,
/// recette dans `notes`. Les notes n'ont pas de champ TDS : TDS et
/// extraction s'ajoutent au texte libre.
pub fn json(capture: &Value, recipe: &Recipe) -> Result<Value> {
    let shot = build(capture)?;
    let id = shot.start_epoch.to_string();
    let samples: Vec<Value> = shot
        .rows
        .iter()
        .map(|r| {
            json!({
                "t": r.t_ms,
                "tt": round2(r.tt), "ct": round2(r.ct),
                "tp": round2(r.tp), "cp": round2(r.cp),
                "fl": round2(r.fl), "tf": round2(r.tf),
                "pf": round2(r.pf), "vf": round2(r.vf),
                "v": round2(r.v), "ev": round2(r.v),
                "pr": 0.0,
                "wp": round2(r.wp),
                "systemInfo": system_info(r.si),
                "phaseNumber": r.phase,
                "phaseDisplayNumber": u32::from(r.phase) + 1,
            })
        })
        .collect();
    let transitions: Vec<Value> = shot
        .transitions
        .iter()
        .map(|t| {
            json!({
                "sampleIndex": t.sample_index,
                "phaseNumber": t.phase,
                "phaseName": t.name,
                "transitionReason": 0,
                "transitionReasonLabel": "Unknown",
            })
        })
        .collect();

    let weight = round2(shot.final_weight);
    let rating = recipe
        .enjoyment
        .map_or(0, |e| (f64::from(e) / 20.0).round() as u8);
    let bean = [recipe.bean_brand.as_deref(), recipe.bean_type.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    let grind = [recipe.grinder.as_deref(), recipe.setting.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    let mut text = Vec::new();
    if let Some(tds) = recipe.tds {
        let mut line = format!("TDS {} %", text_number(tds, 2));
        if let Some(dose) = shot.dose {
            line += &format!(", extraction {} %", text_number(tds * weight / dose, 1));
        }
        text.push(line);
    }
    if let Some(date) = &recipe.roast_date {
        text.push(format!("torréfaction {date}"));
    }
    if let Some(notes) = &recipe.notes {
        text.push(notes.clone());
    }
    let notes = json!({
        "id": id,
        "rating": rating,
        "beanType": bean,
        "doseIn": shot.dose.map_or(String::new(), |d| text_number(d, 1)),
        "doseOut": text_number(weight, 1),
        "ratio": shot.dose.map_or(String::new(), |d| format!("{:.2}", weight / d)),
        "grindSetting": grind,
        "balanceTaste": "balanced",
        "notes": text.join(" · "),
        "brewDuration": "",
        "brewTemperature": text_number(shot.brew_temperature, 1),
    });

    Ok(json!({
        "id": id,
        "version": VERSION,
        "profile": shot.name,
        "profileId": shot.name,
        "timestamp": shot.start_epoch,
        "duration": shot.duration_ms,
        "samples": samples,
        "volume": weight,
        "rating": rating,
        "incomplete": false,
        "sampleInterval": SAMPLE_INTERVAL_MS,
        "fieldsMask": FIELDS_ALL,
        "phaseTransitions": transitions,
        "finalExitReason": 0,
        "finalExitReasonLabel": "Unknown",
        "brewDelay": 0,
        "notes": notes,
        "loaded": true,
        "data": null,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn capture() -> Value {
        let sample = |t_ms: u64, mode: &str, index: Value, pump: u64, weight: f64| {
            json!({
                "t_ms": t_ms, "mode": mode, "phase_index": index, "flags": 0x07,
                "pressure_bar": 8.974, "pressure_setpoint_bar": 9.0, "regulation": "pressure",
                "flow_setpoint_ml_s": 4.5, "flow_ml_s": 1.456, "cup_flow_g_s": 1.42,
                "pump_pct_reported": pump, "weight_g": weight, "volume_ml": 0.0,
                "boiler_temperature_c": 92.21,
            })
        };
        json!({
            "schema": "coffeeflow.hf_capture.v4", "origin": "brew",
            "started_at_unix_s": 1_796_559_377,
            "profile": {
                "format": 1, "name": "single espresso", "dose_g": 7.5, "temperature_c": 90.0,
                "phases": [
                    { "name": "remplissage", "kind": "filling",
                      "pump": { "control": "flow", "flow_ml_s": 4.5 } },
                    { "name": "infusion", "kind": "brew",
                      "pump": { "control": "pressure", "pressure_bar": 9.0 } },
                ],
            },
            "samples": [
                sample(7900, "thermal_preheat", json!(null), 0, 100.0),
                sample(8000, "filling", json!(0), 40, 100.0),
                sample(8200, "infusion", json!(1), 45, 110.0),
                sample(8400, "cooldown", json!(null), 0, 120.8),
            ],
        })
    }

    #[test]
    fn json_export_has_the_shot_fields_the_importers_read() {
        let recipe = Recipe {
            grinder: Some("Mazzer Philos".into()),
            setting: Some("27".into()),
            tds: Some(7.54),
            enjoyment: Some(90),
            bean_brand: Some("ViCafé".into()),
            ..Recipe::default()
        };
        let shot = json(&capture(), &recipe).unwrap();
        assert_eq!(shot["id"], json!("1796559385"));
        assert_eq!(shot["profile"], json!("single espresso"));
        assert_eq!(shot["timestamp"], json!(1_796_559_385));
        assert_eq!(shot["duration"], json!(400));
        assert_eq!(shot["volume"], json!(20.8));
        let samples = shot["samples"].as_array().unwrap();
        assert_eq!(samples.len(), 3);
        assert_eq!(samples[1]["t"], json!(200));
        assert_eq!(samples[1]["cp"], json!(8.97));
        assert_eq!(samples[1]["tp"], json!(9.0));
        assert_eq!(samples[1]["tf"], json!(0.0));
        assert_eq!(samples[0]["tf"], json!(4.5));
        assert_eq!(samples[1]["fl"], json!(1.46));
        assert_eq!(samples[1]["phaseNumber"], json!(1));
        assert_eq!(samples[1]["phaseDisplayNumber"], json!(2));
        assert_eq!(samples[2]["phaseNumber"], json!(1));
        assert_eq!(samples[2]["fl"], json!(0.0));
        assert_eq!(
            samples[1]["systemInfo"]["activeScaleConnected"],
            json!(true)
        );
        assert_eq!(samples[1]["systemInfo"]["raw"], json!(0x016B));
        // Gouttes : enregistrement prolongé, hors de l'infusion pour les lecteurs.
        assert_eq!(samples[1]["systemInfo"]["extendedRecording"], json!(false));
        assert_eq!(samples[2]["systemInfo"]["extendedRecording"], json!(true));
        assert_eq!(
            shot["phaseTransitions"],
            json!([
                { "sampleIndex": 0, "phaseNumber": 0, "phaseName": "remplissage",
                  "transitionReason": 0, "transitionReasonLabel": "Unknown" },
                { "sampleIndex": 1, "phaseNumber": 1, "phaseName": "infusion",
                  "transitionReason": 0, "transitionReasonLabel": "Unknown" },
            ])
        );
        let notes = &shot["notes"];
        assert_eq!(notes["id"], json!("1796559385"));
        assert_eq!(notes["rating"], json!(5));
        assert_eq!(notes["beanType"], json!("ViCafé"));
        assert_eq!(notes["doseIn"], json!("7.5"));
        assert_eq!(notes["doseOut"], json!("20.8"));
        assert_eq!(notes["ratio"], json!("2.77"));
        assert_eq!(notes["grindSetting"], json!("Mazzer Philos 27"));
        assert_eq!(notes["notes"], json!("TDS 7.54 %, extraction 20.9 %"));
        assert_eq!(notes["brewTemperature"], json!("90"));
    }

    #[test]
    fn json_notes_stay_empty_without_a_recipe() {
        let shot = json(&capture(), &Recipe::default()).unwrap();
        assert_eq!(shot["notes"]["rating"], json!(0));
        assert_eq!(shot["notes"]["beanType"], json!(""));
        assert_eq!(shot["notes"]["notes"], json!(""));
        assert_eq!(shot["notes"]["doseIn"], json!("7.5"));
    }
}
