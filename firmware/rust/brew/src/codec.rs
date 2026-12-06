//! Codage binaire à taille fixe d'un profil, pour la configuration stockée.
//!
//! Little-endian, un seul gabarit de `PROFILE_BLOB_LEN` octets : dix
//! emplacements de phase et quatre de condition, les emplacements inutilisés
//! restent à zéro. Les nombres sont des entiers au pas du format (0,01 bar,
//! 0,01 ml/s, 0,1 g, 0,1 s, 0,1 ml, 0,01 de ratio, 0,1 °C) ; la relecture
//! rend le même flottant que la lecture du texte décimal correspondant.
//! Le résultat d'un `decode` doit être revalidé.
//!
//! En-tête (71 octets) :
//!
//! | Octets | Contenu |
//! |---|---|
//! | 0 | version du codage |
//! | 1..3 | dose, 0,1 g (0 : absente) |
//! | 3..5 | température, 0,1 °C |
//! | 5 | anticipation d'arrêt, 0,1 g |
//! | 6 | nombre de phases |
//! | 7..39 | nom du profil |
//! | 39..71 | panier |
//!
//! Phase (54 octets) :
//!
//! | Octets | Contenu |
//! |---|---|
//! | 0..32 | nom |
//! | 32 | bits 0-1 `kind`, 2-3 `control`, 4 transition présente, 5 `from_measured` |
//! | 33 | bits 0-1 `curve`, 2-3 `over`, 4-6 nombre de conditions |
//! | 34..36 | pression, 0,01 bar |
//! | 36..38 | débit, 0,01 ml/s |
//! | 38..40 | longueur de transition, 0,1 |
//! | 40..42 | durée, 0,1 s |
//! | 42..54 | quatre conditions de 3 octets : bits 0-2 mesure, bit 3 opérateur, puis valeur sur 2 octets au pas de la mesure |
//!
//! Pression et débit : `0xFFFF` = absent, `0xFFFE` = `hold`, sinon la valeur.
//! Les textes sont de l'UTF-8 complété de zéros, sur 32 octets.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::profile::{
    Control, Curve, Exit, FORMAT, Kind, Level, MAX_EXITS, MAX_PHASES, Measure, Op, Over, Phase,
    Profile, Pump, TEXT_BYTES, Transition,
};

/// Version du codage, premier octet du gabarit.
pub const BLOB_VERSION: u8 = 1;

const HEADER_LEN: usize = 71;
const PHASE_LEN: usize = 54;
const EXIT_LEN: usize = 3;
/// Taille du profil codé.
pub const PROFILE_BLOB_LEN: usize = HEADER_LEN + MAX_PHASES * PHASE_LEN;

const ABSENT: u16 = 0xFFFF;
const HOLD: u16 = 0xFFFE;
/// Plus grande valeur numérique codable pour pression et débit.
const LEVEL_MAX: u16 = 0xFFFD;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// Longueur différente de `PROFILE_BLOB_LEN`.
    Length,
    /// Version du codage inconnue.
    Version,
    /// Plus de phases ou de conditions que d'emplacements.
    Count,
    /// Code d'énumération inconnu.
    Enum,
    /// Texte qui n'est pas de l'UTF-8 valide.
    Utf8,
    /// Octets non nuls après la fin d'un texte.
    Padding,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            DecodeError::Length => "longueur du profil codé incorrecte",
            DecodeError::Version => "version du codage inconnue",
            DecodeError::Count => "nombre de phases ou de conditions trop grand",
            DecodeError::Enum => "code d'énumération inconnu",
            DecodeError::Utf8 => "texte UTF-8 invalide",
            DecodeError::Padding => "octets non nuls après la fin d'un texte",
        })
    }
}

impl core::error::Error for DecodeError {}

fn units(value: f32, per_unit: f32, max: u16) -> u16 {
    let n = libm::roundf(value * per_unit);
    if n <= 0.0 {
        0
    } else if n >= max as f32 {
        max
    } else {
        n as u16
    }
}

// LLVM replie un choix entre deux flottants constants en une table que le
// backend Xtensa ne sait pas sélectionner (« Cannot select PCREL_WRAPPER ») ;
// `black_box` sur l'entier empêche ce repli.
fn measure_scale(m: Measure) -> f32 {
    let scale: u16 = match m {
        Measure::Weight | Measure::Pumped => 10,
        Measure::Ratio | Measure::Pressure | Measure::Flow => 100,
    };
    f32::from(core::hint::black_box(scale))
}

fn level_code(l: &Option<Level>) -> u16 {
    match l {
        None => ABSENT,
        Some(Level::Hold) => HOLD,
        Some(Level::Value(v)) => units(*v, 100.0, LEVEL_MAX),
    }
}

fn put_u16(out: &mut [u8], at: usize, v: u16) {
    out[at..at + 2].copy_from_slice(&v.to_le_bytes());
}

fn put_text(out: &mut [u8], at: usize, text: &str) {
    let mut n = text.len().min(TEXT_BYTES);
    while !text.is_char_boundary(n) {
        n -= 1;
    }
    out[at..at + n].copy_from_slice(&text.as_bytes()[..n]);
}

fn kind_code(k: Kind) -> u8 {
    k as u8
}

/// Code le profil, supposé valide.
pub fn encode(profile: &Profile) -> [u8; PROFILE_BLOB_LEN] {
    let mut out = [0u8; PROFILE_BLOB_LEN];
    out[0] = BLOB_VERSION;
    put_u16(
        &mut out,
        1,
        profile.dose_g.map_or(0, |d| units(d, 10.0, u16::MAX)),
    );
    put_u16(&mut out, 3, units(profile.temperature_c, 10.0, u16::MAX));
    out[5] = units(profile.stop_lead_g, 10.0, 255) as u8;
    let phases = profile.phases.len().min(MAX_PHASES);
    out[6] = phases as u8;
    put_text(&mut out, 7, &profile.name);
    put_text(&mut out, 39, &profile.basket);

    for (i, phase) in profile.phases.iter().take(MAX_PHASES).enumerate() {
        let base = HEADER_LEN + i * PHASE_LEN;
        put_text(&mut out, base, &phase.name);
        let mut a = kind_code(phase.kind) | (phase.pump.control as u8) << 2;
        let mut b = 0u8;
        let mut length = 0;
        if let Some(t) = &phase.transition {
            a |= 1 << 4 | (t.from_measured as u8) << 5;
            b |= t.curve as u8 | (t.over as u8) << 2;
            length = units(t.length, 10.0, u16::MAX);
        }
        let exits = phase.exits.len().min(MAX_EXITS);
        b |= (exits as u8) << 4;
        out[base + 32] = a;
        out[base + 33] = b;
        put_u16(&mut out, base + 34, level_code(&phase.pump.pressure_bar));
        put_u16(&mut out, base + 36, level_code(&phase.pump.flow_ml_s));
        put_u16(&mut out, base + 38, length);
        put_u16(&mut out, base + 40, units(phase.duration_s, 10.0, u16::MAX));
        for (j, exit) in phase.exits.iter().take(MAX_EXITS).enumerate() {
            let at = base + 42 + j * EXIT_LEN;
            out[at] = exit.measure as u8 | (exit.op as u8) << 3;
            put_u16(
                &mut out,
                at + 1,
                units(exit.value, measure_scale(exit.measure), u16::MAX),
            );
        }
    }
    out
}

fn get_u16(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn get_text(b: &[u8], at: usize) -> Result<String, DecodeError> {
    let field = &b[at..at + TEXT_BYTES];
    let n = field.iter().position(|&c| c == 0).unwrap_or(TEXT_BYTES);
    if field[n..].iter().any(|&c| c != 0) {
        return Err(DecodeError::Padding);
    }
    core::str::from_utf8(&field[..n])
        .map(String::from)
        .map_err(|_| DecodeError::Utf8)
}

fn get_level(b: &[u8], at: usize) -> Option<Level> {
    match get_u16(b, at) {
        ABSENT => None,
        HOLD => Some(Level::Hold),
        n => Some(Level::Value(n as f32 / 100.0)),
    }
}

fn kind_from(code: u8) -> Result<Kind, DecodeError> {
    match code {
        0 => Ok(Kind::Filling),
        1 => Ok(Kind::Preinfusion),
        2 => Ok(Kind::Ramp),
        3 => Ok(Kind::Brew),
        _ => Err(DecodeError::Enum),
    }
}

fn control_from(code: u8) -> Result<Control, DecodeError> {
    match code {
        0 => Ok(Control::Off),
        1 => Ok(Control::Pressure),
        2 => Ok(Control::Flow),
        _ => Err(DecodeError::Enum),
    }
}

fn curve_from(code: u8) -> Curve {
    match code {
        0 => Curve::Linear,
        1 => Curve::EaseIn,
        2 => Curve::EaseOut,
        _ => Curve::EaseInOut,
    }
}

fn over_from(code: u8) -> Result<Over, DecodeError> {
    match code {
        0 => Ok(Over::Time),
        1 => Ok(Over::Weight),
        2 => Ok(Over::Pumped),
        _ => Err(DecodeError::Enum),
    }
}

fn measure_from(code: u8) -> Result<Measure, DecodeError> {
    match code {
        0 => Ok(Measure::Weight),
        1 => Ok(Measure::Ratio),
        2 => Ok(Measure::Pressure),
        3 => Ok(Measure::Flow),
        4 => Ok(Measure::Pumped),
        _ => Err(DecodeError::Enum),
    }
}

/// Relit un profil. Ne vérifie ni bornes ni règles : appeler `validate`.
pub fn decode(bytes: &[u8]) -> Result<Profile, DecodeError> {
    if bytes.len() != PROFILE_BLOB_LEN {
        return Err(DecodeError::Length);
    }
    if bytes[0] != BLOB_VERSION {
        return Err(DecodeError::Version);
    }
    let count = bytes[6] as usize;
    if count > MAX_PHASES {
        return Err(DecodeError::Count);
    }
    let dose = get_u16(bytes, 1);
    let mut phases = Vec::with_capacity(count);
    for i in 0..count {
        let base = HEADER_LEN + i * PHASE_LEN;
        let (a, b) = (bytes[base + 32], bytes[base + 33]);
        let exit_count = (b >> 4 & 0b111) as usize;
        if exit_count > MAX_EXITS {
            return Err(DecodeError::Count);
        }
        let transition = if a & 1 << 4 != 0 {
            Some(Transition {
                curve: curve_from(b & 0b11),
                over: over_from(b >> 2 & 0b11)?,
                length: get_u16(bytes, base + 38) as f32 / 10.0,
                from_measured: a & 1 << 5 != 0,
            })
        } else {
            None
        };
        let mut exits = Vec::with_capacity(exit_count);
        for j in 0..exit_count {
            let at = base + 42 + j * EXIT_LEN;
            let measure = measure_from(bytes[at] & 0b111)?;
            exits.push(Exit {
                measure,
                op: if bytes[at] & 1 << 3 != 0 {
                    Op::Lte
                } else {
                    Op::Gte
                },
                value: get_u16(bytes, at + 1) as f32 / measure_scale(measure),
            });
        }
        phases.push(Phase {
            name: get_text(bytes, base)?,
            kind: kind_from(a & 0b11)?,
            pump: Pump {
                control: control_from(a >> 2 & 0b11)?,
                pressure_bar: get_level(bytes, base + 34),
                flow_ml_s: get_level(bytes, base + 36),
            },
            transition,
            duration_s: get_u16(bytes, base + 40) as f32 / 10.0,
            exits,
        });
    }
    Ok(Profile {
        format: FORMAT,
        name: get_text(bytes, 7)?,
        basket: get_text(bytes, 39)?,
        dose_g: (dose != 0).then(|| dose as f32 / 10.0),
        temperature_c: get_u16(bytes, 3) as f32 / 10.0,
        stop_lead_g: bytes[5] as f32 / 10.0,
        phases,
    })
}
