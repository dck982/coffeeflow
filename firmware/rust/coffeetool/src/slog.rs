//! Conversion d'une capture HF en journal binaire `.slog` de Gaggimate
//! (version 8), lu par leur interface et les sites qui reprennent leur
//! historique. Écrit d'après la description du format : en-tête de 512
//! octets, puis un enregistrement de 30 octets par échantillon, tout en
//! little-endian, valeurs entières mises à l'échelle.

use anyhow::Result;
use serde_json::Value;

use crate::capture::{
    PRESSURE_VALID, SCALE_PRESENT, Version, checked, num, pump_stopped, segment_of, v4_goals,
    weight_flow,
};

const MAGIC: u32 = 0x544F_4853; // « SHOT »
const VERSION: u8 = 8;
const HEADER_SIZE: usize = 512;
const SAMPLE_SIZE: usize = 30;
/// Les 14 champs de l'enregistrement sont présents.
const FIELDS_ALL: u32 = 0x3FFF;
const MAX_TRANSITIONS: usize = 12;
const TRANSITION_SIZE: usize = 29;
const PHASE_NAME_SIZE: usize = 25;
const PROFILE_ID_SIZE: usize = 32;
const PROFILE_NAME_SIZE: usize = 48;

// Bits de `si` (état du système).
const SI_SHOT_STARTED_VOLUMETRIC: u16 = 0x0001;
const SI_CURRENTLY_VOLUMETRIC: u16 = 0x0002;
const SI_VOLUMETRIC_AVAILABLE: u16 = 0x0008;
const SI_PROCESS_IS_BREW: u16 = 0x0020;
const SI_TARGET_IS_VOLUMETRIC: u16 = 0x0040;
const SI_ACTIVE_SCALE_CONNECTED: u16 = 0x0100;

// Bornes des valeurs codées, celles des fichiers écrits par Gaggimate.
const TEMPERATURE_MAX: f64 = 2000.0; // 200,0 °C
const PRESSURE_MAX: f64 = 200.0; // 20,0 bar
const WEIGHT_MAX: f64 = 10000.0; // 1 000,0 g
const FLOW_LIMIT: f64 = 2000.0; // ± 20,00 ml/s

fn unsigned(value: f64, scale: f64, max: f64) -> u16 {
    (value * scale).round().clamp(0.0, max) as u16
}

fn signed(value: f64, scale: f64) -> i16 {
    (value * scale).round().clamp(-FLOW_LIMIT, FLOW_LIMIT) as i16
}

/// Texte UTF-8 tronqué sans couper un caractère, terminé par un zéro, dans
/// un champ de `size` octets.
fn text_field(out: &mut Vec<u8>, text: &str, size: usize) {
    let mut end = text.len().min(size - 1);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    out.extend_from_slice(&text.as_bytes()[..end]);
    out.resize(out.len() + size - end, 0);
}

struct Transition {
    sample_index: u16,
    phase: u8,
    name: String,
}

/// Convertit une capture `brew` en `.slog`. Le pas reste celui de la capture
/// (100 ms) : depuis la version 6, `t` est le temps écoulé réel. La
/// résistance de la galette (`pr`) reste à 0 : Gaggimate y met la sortie de
/// son modèle de régulation, dans une unité qui n'est pas nos bar·s/g.
pub fn convert(capture: &Value) -> Result<Vec<u8>> {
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
    let mut current = None;
    for (index, s) in samples.iter().enumerate() {
        let Some(segment) = segment_of(version, s).filter(|seg| *seg <= phase_count) else {
            continue;
        };
        if current != Some(segment) && transitions.len() < MAX_TRANSITIONS {
            let phase = segment - 1;
            let name = phase_names
                .get(phase as usize)
                .filter(|name| !name.is_empty())
                .cloned()
                .unwrap_or_else(|| format!("Phase {segment}"));
            transitions.push(Transition {
                sample_index: index.min(u16::MAX as usize) as u16,
                phase: phase as u8,
                name,
            });
        }
        current = Some(segment);
    }

    let mut records = Vec::with_capacity(n * SAMPLE_SIZE);
    for (i, s) in samples.iter().enumerate() {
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
        let weight = weights[i].unwrap_or(0.0).max(0.0);
        let mut si = SI_PROCESS_IS_BREW;
        if weights[i].is_some() {
            // Pas d'infusion sans balance, et l'arrêt se fait au poids.
            si |= SI_ACTIVE_SCALE_CONNECTED
                | SI_VOLUMETRIC_AVAILABLE
                | SI_SHOT_STARTED_VOLUMETRIC
                | SI_CURRENTLY_VOLUMETRIC
                | SI_TARGET_IS_VOLUMETRIC;
        }
        let elapsed_ms = (times[i] - t0).max(0.0).round() as u32;
        records.extend_from_slice(&elapsed_ms.to_le_bytes());
        for value in [
            unsigned(brew_temperature, 10.0, TEMPERATURE_MAX),
            unsigned(
                num(s, "boiler_temperature_c").unwrap_or(0.0),
                10.0,
                TEMPERATURE_MAX,
            ),
            unsigned(pressure_goal[i], 10.0, PRESSURE_MAX),
            unsigned(pressure, 10.0, PRESSURE_MAX),
        ] {
            records.extend_from_slice(&value.to_le_bytes());
        }
        for value in [
            signed(flow, 100.0),
            signed(flow_goal[i], 100.0),
            signed(num(s, "cup_flow_g_s").unwrap_or(0.0), 100.0),
            signed(by_weight[i], 100.0),
        ] {
            records.extend_from_slice(&value.to_le_bytes());
        }
        for value in [
            unsigned(weight, 10.0, WEIGHT_MAX),
            unsigned(weight, 10.0, WEIGHT_MAX),
            0,
            si,
            unsigned(
                num(s, "volume_ml").unwrap_or(0.0) - volume0,
                10.0,
                WEIGHT_MAX,
            ),
        ] {
            records.extend_from_slice(&value.to_le_bytes());
        }
    }

    let duration_ms = (times[n - 1] - t0).max(0.0).round() as u32;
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
    let final_weight = weights.iter().flatten().fold(0.0f64, |a, &w| a.max(w));
    let name = capture
        .pointer("/profile/name")
        .and_then(Value::as_str)
        .unwrap_or("coffeeflow");

    let mut out = Vec::with_capacity(HEADER_SIZE + records.len());
    out.extend_from_slice(&MAGIC.to_le_bytes());
    out.push(VERSION);
    out.push(SAMPLE_SIZE as u8);
    out.extend_from_slice(&(HEADER_SIZE as u16).to_le_bytes());
    // Pas nominal de la capture.
    out.extend_from_slice(&100u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&FIELDS_ALL.to_le_bytes());
    out.extend_from_slice(&(n as u32).to_le_bytes());
    out.extend_from_slice(&duration_ms.to_le_bytes());
    out.extend_from_slice(&start_epoch.to_le_bytes());
    text_field(&mut out, name, PROFILE_ID_SIZE);
    text_field(&mut out, name, PROFILE_NAME_SIZE);
    out.extend_from_slice(&unsigned(final_weight, 10.0, WEIGHT_MAX).to_le_bytes());
    for slot in 0..MAX_TRANSITIONS {
        match transitions.get(slot) {
            Some(t) => {
                out.extend_from_slice(&t.sample_index.to_le_bytes());
                out.push(t.phase);
                // Raison de fin de la phase précédente : inconnue.
                out.push(0);
                text_field(&mut out, &t.name, PHASE_NAME_SIZE);
            }
            None => out.resize(out.len() + TRANSITION_SIZE, 0),
        }
    }
    out.push(transitions.len() as u8);
    // Raison de fin du tir : inconnue ; anticipation d'arrêt en ms : sans objet.
    out.push(0);
    out.extend_from_slice(&0u16.to_le_bytes());
    out.resize(HEADER_SIZE, 0);
    out.extend_from_slice(&records);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn u16_at(bytes: &[u8], at: usize) -> u16 {
        u16::from_le_bytes([bytes[at], bytes[at + 1]])
    }
    fn i16_at(bytes: &[u8], at: usize) -> i16 {
        i16::from_le_bytes([bytes[at], bytes[at + 1]])
    }
    fn u32_at(bytes: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
    }
    fn text_at(bytes: &[u8], at: usize, size: usize) -> String {
        let field = &bytes[at..at + size];
        let end = field.iter().position(|b| *b == 0).unwrap();
        String::from_utf8(field[..end].to_vec()).unwrap()
    }

    /// Pré-chauffe, remplissage en débit, infusion en pression, gouttes.
    fn capture() -> Value {
        let sample = |t_ms: u64, mode: &str, index: Value, pump: u64, weight: f64, volume: f64| {
            json!({
                "t_ms": t_ms, "mode": mode, "phase_index": index, "flags": 0x07,
                "pressure_bar": 8.97, "pressure_setpoint_bar": 9.0, "regulation": "pressure",
                "flow_setpoint_ml_s": 4.5, "flow_ml_s": 1.46, "cup_flow_g_s": 1.42,
                "pump_pct_reported": pump, "weight_g": weight, "volume_ml": volume,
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
                      "pump": { "control": "pressure", "pressure_bar": 9.0, "flow_ml_s": 9.0 } },
                ],
            },
            "samples": [
                sample(7900, "thermal_preheat", json!(null), 0, 100.0, 0.0),
                sample(8000, "filling", json!(0), 40, 100.0, 0.0),
                sample(8100, "filling", json!(0), 40, 100.0, 0.4),
                sample(8200, "infusion", json!(1), 45, 101.0, 0.8),
                sample(8300, "infusion", json!(1), 45, 120.8, 1.2),
                sample(8400, "cooldown", json!(null), 0, 120.6, 1.2),
            ],
        })
    }

    #[test]
    fn header_follows_the_v8_layout() {
        let bytes = convert(&capture()).unwrap();
        assert_eq!(bytes.len(), HEADER_SIZE + 5 * SAMPLE_SIZE);
        assert_eq!(&bytes[0..4], b"SHOT");
        assert_eq!(bytes[4], 8);
        assert_eq!(bytes[5], 30);
        assert_eq!(u16_at(&bytes, 6), 512);
        assert_eq!(u32_at(&bytes, 12), 0x3FFF);
        assert_eq!(u32_at(&bytes, 16), 5);
        assert_eq!(u32_at(&bytes, 20), 400);
        // Le remplissage commence 8 s après le départ de la capture.
        assert_eq!(u32_at(&bytes, 24), 1_796_559_385);
        assert_eq!(text_at(&bytes, 28, 32), "single espresso");
        assert_eq!(text_at(&bytes, 60, 48), "single espresso");
        // Poids final : le maximum, 20,8 g.
        assert_eq!(u16_at(&bytes, 108), 208);
        // Deux transitions : remplissage à l'échantillon 0, infusion au 2.
        assert_eq!(bytes[458], 2);
        assert_eq!((u16_at(&bytes, 110), bytes[112]), (0, 0));
        assert_eq!(text_at(&bytes, 114, 25), "remplissage");
        assert_eq!((u16_at(&bytes, 139), bytes[141]), (2, 1));
        assert_eq!(text_at(&bytes, 143, 25), "infusion");
    }

    #[test]
    fn samples_are_scaled_integers() {
        let bytes = convert(&capture()).unwrap();
        let record = |i: usize| HEADER_SIZE + i * SAMPLE_SIZE;
        // Remplissage, en débit : objectif de débit, pas de pression.
        let r = record(1);
        assert_eq!(u32_at(&bytes, r), 100);
        assert_eq!(u16_at(&bytes, r + 4), 900); // consigne 90 °C
        assert_eq!(u16_at(&bytes, r + 6), 922); // NTC
        assert_eq!(u16_at(&bytes, r + 8), 0); // objectif de pression
        assert_eq!(u16_at(&bytes, r + 10), 90); // 8,97 bar
        assert_eq!(i16_at(&bytes, r + 12), 146);
        assert_eq!(i16_at(&bytes, r + 14), 450); // objectif de débit
        assert_eq!(u16_at(&bytes, r + 28), 4); // 0,4 ml pompés
        // Infusion, en pression : 9 bar, pas d'objectif de débit (limite).
        let r = record(3);
        assert_eq!(u16_at(&bytes, r + 8), 90);
        assert_eq!(i16_at(&bytes, r + 14), 0);
        assert_eq!(i16_at(&bytes, r + 16), 142); // débit à la galette
        assert_eq!(u16_at(&bytes, r + 20), 208); // poids
        assert_eq!(u16_at(&bytes, r + 22), 208); // poids estimé
        assert_eq!(u16_at(&bytes, r + 24), 0); // résistance non reprise
        assert_eq!(
            u16_at(&bytes, r + 26),
            0x0020 | 0x0100 | 0x0008 | 0x0001 | 0x0002 | 0x0040
        );
        // Gouttes : pompe arrêtée, débit Digmesa à 0.
        assert_eq!(i16_at(&bytes, record(4) + 12), 0);
    }

    #[test]
    fn long_names_are_cut_on_a_character_boundary() {
        let mut out = Vec::new();
        text_field(&mut out, "pré-infusion très très longue", 8);
        assert_eq!(out.len(), 8);
        // 7 octets au plus avant le zéro : « é » en compte deux.
        assert_eq!(text_at(&out, 0, 8), "pré-in");
    }
}
