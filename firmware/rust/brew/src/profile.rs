//! Types du profil, bornes et validation.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::OPV_LIMIT_BAR;

/// Numéro du format de fichier.
pub const FORMAT: u8 = 1;

/// Bornes et pas d'une valeur numérique. Le pas part du minimum.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    pub min: f32,
    pub max: f32,
    pub step: f32,
}

pub const DOSE_G: Range = Range {
    min: 3.0,
    max: 30.0,
    step: 0.1,
};
/// Mêmes bornes que `brew_temperature_c` de la configuration de l'écran.
pub const TEMPERATURE_C: Range = Range {
    min: 50.0,
    max: 95.0,
    step: 0.5,
};
pub const STOP_LEAD_G: Range = Range {
    min: 0.0,
    max: 20.0,
    step: 0.5,
};
pub const PRESSURE_BAR: Range = Range {
    min: 0.0,
    max: OPV_LIMIT_BAR,
    step: 0.01,
};
pub const FLOW_ML_S: Range = Range {
    min: 0.0,
    max: 15.0,
    step: 0.01,
};
pub const DURATION_S: Range = Range {
    min: 0.5,
    max: 300.0,
    step: 0.1,
};
/// Longueur de transition : secondes, grammes ou millilitres selon `over`.
/// 0 vaut « la durée de la phase » ; le maximum couvre le plus grand des
/// trois (pumped, 500 ml).
pub const TRANSITION_LENGTH: Range = Range {
    min: 0.0,
    max: 500.0,
    step: 0.1,
};

/// Bornes des conditions de fin, par mesure.
pub const EXIT_WEIGHT_G: Range = Range {
    min: 0.0,
    max: 200.0,
    step: 0.1,
};
pub const EXIT_RATIO: Range = Range {
    min: 0.0,
    max: 20.0,
    step: 0.01,
};
pub const EXIT_PRESSURE_BAR: Range = PRESSURE_BAR;
pub const EXIT_FLOW_ML_S: Range = FLOW_ML_S;
pub const EXIT_PUMPED_ML: Range = Range {
    min: 0.0,
    max: 500.0,
    step: 0.1,
};

pub const MIN_PHASES: usize = 1;
pub const MAX_PHASES: usize = 10;
pub const MAX_EXITS: usize = 4;

/// Longueurs de texte, en caractères Unicode (minimum, maximum).
pub const NAME_CHARS: (usize, usize) = (1, 20);
pub const BASKET_CHARS: (usize, usize) = (0, 24);
pub const PHASE_NAME_CHARS: (usize, usize) = (1, 24);
/// Place d'un texte dans le codage binaire, en octets UTF-8.
pub const TEXT_BYTES: usize = 32;

/// Valeur d'une consigne ou d'une limite : un nombre, ou « la mesure à
/// l'entrée de la phase ».
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Level {
    Hold,
    Value(f32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Kind {
    Filling,
    Preinfusion,
    Ramp,
    Brew,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Control {
    Off,
    Pressure,
    Flow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Curve {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Over {
    Time,
    Weight,
    Pumped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Measure {
    Weight,
    Ratio,
    Pressure,
    Flow,
    Pumped,
}

impl Measure {
    pub const fn range(self) -> Range {
        match self {
            Measure::Weight => EXIT_WEIGHT_G,
            Measure::Ratio => EXIT_RATIO,
            Measure::Pressure => EXIT_PRESSURE_BAR,
            Measure::Flow => EXIT_FLOW_ML_S,
            Measure::Pumped => EXIT_PUMPED_ML,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Op {
    #[cfg_attr(feature = "serde", serde(rename = ">="))]
    Gte,
    #[cfg_attr(feature = "serde", serde(rename = "<="))]
    Lte,
}

/// Consigne de pompe. `pressure_bar` est la consigne en mode `Pressure`, la
/// limite en mode `Flow` ; `flow_ml_s` l'inverse. Absente, la limite de
/// pression vaut `OPV_LIMIT_BAR` et la limite de débit n'existe pas.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct Pump {
    pub control: Control,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub pressure_bar: Option<Level>,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub flow_ml_s: Option<Level>,
}

/// Passage progressif de la consigne précédente (ou de la mesure) à celle de
/// la phase. `length` s'exprime selon `over` ; 0 vaut la durée de la phase.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct Transition {
    pub curve: Curve,
    pub over: Over,
    #[cfg_attr(feature = "serde", serde(default))]
    pub length: f32,
    #[cfg_attr(feature = "serde", serde(default))]
    pub from_measured: bool,
}

/// Condition de fin de phase.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct Exit {
    pub measure: Measure,
    pub op: Op,
    pub value: f32,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct Phase {
    pub name: String,
    pub kind: Kind,
    pub pump: Pump,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub transition: Option<Transition>,
    pub duration_s: f32,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub exits: Vec<Exit>,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct Profile {
    pub format: u8,
    pub name: String,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "String::is_empty")
    )]
    pub basket: String,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub dose_g: Option<f32>,
    pub temperature_c: f32,
    pub stop_lead_g: f32,
    pub phases: Vec<Phase>,
}

#[cfg(feature = "serde")]
mod level_serde {
    use super::Level;
    use core::fmt;
    use serde::de::{self, Visitor};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    impl Serialize for Level {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            match self {
                Level::Hold => s.serialize_str("hold"),
                Level::Value(v) => s.serialize_f32(*v),
            }
        }
    }

    struct LevelVisitor;

    impl Visitor<'_> for LevelVisitor {
        type Value = Level;

        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("un nombre ou la chaîne \"hold\"")
        }

        fn visit_f64<E: de::Error>(self, v: f64) -> Result<Level, E> {
            Ok(Level::Value(v as f32))
        }

        fn visit_i64<E: de::Error>(self, v: i64) -> Result<Level, E> {
            Ok(Level::Value(v as f32))
        }

        fn visit_u64<E: de::Error>(self, v: u64) -> Result<Level, E> {
            Ok(Level::Value(v as f32))
        }

        fn visit_str<E: de::Error>(self, v: &str) -> Result<Level, E> {
            if v == "hold" {
                Ok(Level::Hold)
            } else {
                Err(E::invalid_value(de::Unexpected::Str(v), &self))
            }
        }
    }

    impl<'de> Deserialize<'de> for Level {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Level, D::Error> {
            d.deserialize_any(LevelVisitor)
        }
    }
}

/// Pourquoi une valeur est refusée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// Numéro de format inconnu.
    UnknownFormat,
    /// Valeur absente ou non finie.
    NotFinite,
    /// Hors des bornes.
    OutOfRange,
    /// Ne tombe pas sur le pas du format.
    OffStep,
    /// Trop peu d'éléments.
    TooFew,
    /// Trop d'éléments.
    TooMany,
    /// Texte trop court en caractères.
    TextTooShort,
    /// Texte trop long en caractères.
    TextTooLong,
    /// Texte qui ne tient pas sur 32 octets UTF-8.
    TextTooManyBytes,
    /// Espace en tête ou en fin de texte.
    TextPadded,
    /// Caractère de contrôle dans un texte.
    TextControl,
    /// Consigne absente alors que le mode l'exige.
    SetpointMissing,
    /// Consigne ou limite présente alors que la pompe est arrêtée.
    PumpOffWithValue,
    /// Le `kind` décroît par rapport à la phase précédente.
    KindDecreasing,
    /// Condition `ratio` sans `dose_g`.
    RatioNeedsDose,
    /// Aucune condition `weight` ni `ratio` dans le profil.
    NoWeightExit,
    /// Condition de pression au-dessus de la limite de l'OPV.
    PressureAboveOpv,
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Reason::UnknownFormat => "numéro de format inconnu",
            Reason::NotFinite => "valeur non finie",
            Reason::OutOfRange => "hors des bornes",
            Reason::OffStep => "hors du pas",
            Reason::TooFew => "pas assez d'éléments",
            Reason::TooMany => "trop d'éléments",
            Reason::TextTooShort => "texte trop court",
            Reason::TextTooLong => "texte trop long",
            Reason::TextTooManyBytes => "texte de plus de 32 octets en UTF-8",
            Reason::TextPadded => "espace en tête ou en fin",
            Reason::TextControl => "caractère de contrôle",
            Reason::SetpointMissing => "consigne absente",
            Reason::PumpOffWithValue => "pompe arrêtée : ni consigne ni limite",
            Reason::KindDecreasing => "le kind ne peut pas décroître",
            Reason::RatioNeedsDose => "condition ratio sans dose_g",
            Reason::NoWeightExit => "aucune condition weight ou ratio",
            Reason::PressureAboveOpv => "pression au-dessus de la limite de l'OPV",
        })
    }
}

/// Premier défaut d'un profil : où (phase, condition) et quel champ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValidationError {
    pub phase: Option<usize>,
    pub exit: Option<usize>,
    /// Chemin du champ dans le fichier, par exemple `pump.pressure_bar`.
    pub field: &'static str,
    pub reason: Reason,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let Some(p) = self.phase {
            write!(f, "phase {}", p + 1)?;
            if let Some(e) = self.exit {
                write!(f, ", condition {}", e + 1)?;
            }
            f.write_str(", ")?;
        }
        write!(f, "{} : {}", self.field, self.reason)
    }
}

impl core::error::Error for ValidationError {}

fn err(
    phase: Option<usize>,
    exit: Option<usize>,
    field: &'static str,
    reason: Reason,
) -> ValidationError {
    ValidationError {
        phase,
        exit,
        field,
        reason,
    }
}

/// Vérifie bornes et pas. La tolérance d'arrondi est la moitié d'un centième
/// du pas.
pub fn check_range(value: f32, r: Range) -> Result<(), Reason> {
    if !value.is_finite() {
        return Err(Reason::NotFinite);
    }
    let (v, min, max, step) = (value as f64, r.min as f64, r.max as f64, r.step as f64);
    let tolerance = step * 0.005;
    if v < min - tolerance || v > max + tolerance {
        return Err(Reason::OutOfRange);
    }
    let scaled = (v - min) / step;
    if libm::fabs(scaled - libm::round(scaled)) > 0.005 {
        return Err(Reason::OffStep);
    }
    Ok(())
}

fn check_text(text: &str, chars: (usize, usize), edges: bool) -> Result<(), Reason> {
    let n = text.chars().count();
    if n < chars.0 {
        return Err(Reason::TextTooShort);
    }
    if n > chars.1 {
        return Err(Reason::TextTooLong);
    }
    if text.len() > TEXT_BYTES {
        return Err(Reason::TextTooManyBytes);
    }
    if text.chars().any(char::is_control) {
        return Err(Reason::TextControl);
    }
    if edges && text.trim() != text {
        return Err(Reason::TextPadded);
    }
    Ok(())
}

impl Profile {
    /// Premier défaut trouvé, dans l'ordre du fichier.
    pub fn validate(&self) -> Result<(), ValidationError> {
        let top = |field, reason| Err(err(None, None, field, reason));
        if self.format != FORMAT {
            return top("format", Reason::UnknownFormat);
        }
        if let Err(r) = check_text(&self.name, NAME_CHARS, true) {
            return top("name", r);
        }
        if let Err(r) = check_text(&self.basket, BASKET_CHARS, false) {
            return top("basket", r);
        }
        if let Some(d) = self.dose_g
            && let Err(r) = check_range(d, DOSE_G)
        {
            return top("dose_g", r);
        }
        if let Err(r) = check_range(self.temperature_c, TEMPERATURE_C) {
            return top("temperature_c", r);
        }
        if let Err(r) = check_range(self.stop_lead_g, STOP_LEAD_G) {
            return top("stop_lead_g", r);
        }
        if self.phases.len() < MIN_PHASES {
            return top("phases", Reason::TooFew);
        }
        if self.phases.len() > MAX_PHASES {
            return top("phases", Reason::TooMany);
        }

        let mut previous = Kind::Filling;
        let mut has_weight = false;
        for (i, phase) in self.phases.iter().enumerate() {
            if phase.kind < previous {
                return Err(err(Some(i), None, "kind", Reason::KindDecreasing));
            }
            previous = phase.kind;
            phase.validate(i, self.dose_g.is_some())?;
            has_weight |= phase
                .exits
                .iter()
                .any(|e| matches!(e.measure, Measure::Weight | Measure::Ratio));
        }
        if !has_weight {
            return top("phases", Reason::NoWeightExit);
        }
        Ok(())
    }

    /// Plus grande condition `weight` ou `ratio` (ratio × dose), en grammes.
    pub fn target_weight_g(&self) -> Option<f32> {
        let mut best: Option<f32> = None;
        for exit in self.phases.iter().flat_map(|p| p.exits.iter()) {
            let grams = match exit.measure {
                Measure::Weight => exit.value,
                Measure::Ratio => match self.dose_g {
                    Some(dose) => exit.value * dose,
                    None => continue,
                },
                _ => continue,
            };
            best = Some(best.map_or(grams, |b| b.max(grams)));
        }
        best
    }
}

impl Phase {
    fn validate(&self, i: usize, has_dose: bool) -> Result<(), ValidationError> {
        let at = |field, reason| Err(err(Some(i), None, field, reason));
        if let Err(r) = check_text(&self.name, PHASE_NAME_CHARS, false) {
            return at("name", r);
        }
        self.pump.validate(i)?;
        if let Some(t) = &self.transition
            && let Err(r) = check_range(t.length, TRANSITION_LENGTH)
        {
            return at("transition.length", r);
        }
        if let Err(r) = check_range(self.duration_s, DURATION_S) {
            return at("duration_s", r);
        }
        if self.exits.len() > MAX_EXITS {
            return at("exits", Reason::TooMany);
        }
        for (j, exit) in self.exits.iter().enumerate() {
            let on = |field, reason| Err(err(Some(i), Some(j), field, reason));
            if exit.measure == Measure::Ratio && !has_dose {
                return on("dose_g", Reason::RatioNeedsDose);
            }
            if exit.measure == Measure::Pressure && exit.value > OPV_LIMIT_BAR {
                return on("exits.value", Reason::PressureAboveOpv);
            }
            if let Err(r) = check_range(exit.value, exit.measure.range()) {
                return on("exits.value", r);
            }
        }
        Ok(())
    }
}

impl Pump {
    fn validate(&self, i: usize) -> Result<(), ValidationError> {
        let at = |field, reason| Err(err(Some(i), None, field, reason));
        let level = |l: &Option<Level>, r: Range| match l {
            Some(Level::Value(v)) => check_range(*v, r),
            _ => Ok(()),
        };
        match self.control {
            Control::Off => {
                if self.pressure_bar.is_some() {
                    return at("pump.pressure_bar", Reason::PumpOffWithValue);
                }
                if self.flow_ml_s.is_some() {
                    return at("pump.flow_ml_s", Reason::PumpOffWithValue);
                }
            }
            Control::Pressure => {
                if self.pressure_bar.is_none() {
                    return at("pump.pressure_bar", Reason::SetpointMissing);
                }
            }
            Control::Flow => {
                if self.flow_ml_s.is_none() {
                    return at("pump.flow_ml_s", Reason::SetpointMissing);
                }
            }
        }
        if let Err(r) = level(&self.pressure_bar, PRESSURE_BAR) {
            return at("pump.pressure_bar", r);
        }
        if let Err(r) = level(&self.flow_ml_s, FLOW_ML_S) {
            return at("pump.flow_ml_s", r);
        }
        Ok(())
    }
}

fn text(s: &str) -> String {
    String::from(s)
}

/// Profil `single espresso`, embarqué dans le firmware tant qu'aucun autre
/// n'est chargé.
pub fn default_profile() -> Profile {
    let exit = |measure, op, value| Exit { measure, op, value };
    let pump = |control, pressure_bar: Option<f32>, flow_ml_s: Option<f32>| Pump {
        control,
        pressure_bar: pressure_bar.map(Level::Value),
        flow_ml_s: flow_ml_s.map(Level::Value),
    };
    Profile {
        format: FORMAT,
        name: text("single espresso"),
        basket: text("LM1 41 mm"),
        dose_g: Some(7.5),
        temperature_c: 90.0,
        stop_lead_g: 0.5,
        phases: alloc::vec![
            Phase {
                name: text("remplissage"),
                kind: Kind::Filling,
                pump: pump(Control::Flow, None, Some(4.5)),
                transition: None,
                duration_s: 10.0,
                exits: alloc::vec![exit(Measure::Pressure, Op::Gte, 0.8)],
            },
            Phase {
                name: text("pré-infusion"),
                kind: Kind::Preinfusion,
                pump: pump(Control::Flow, Some(2.75), Some(2.8)),
                transition: None,
                duration_s: 6.0,
                exits: Vec::new(),
            },
            Phase {
                name: text("montée"),
                kind: Kind::Ramp,
                pump: pump(Control::Flow, Some(9.0), Some(9.0)),
                transition: Some(Transition {
                    curve: Curve::Linear,
                    over: Over::Time,
                    length: 2.5,
                    from_measured: false,
                }),
                duration_s: 15.0,
                exits: alloc::vec![exit(Measure::Pressure, Op::Gte, 8.0)],
            },
            Phase {
                name: text("infusion"),
                kind: Kind::Brew,
                pump: pump(Control::Pressure, Some(9.0), Some(9.0)),
                transition: None,
                duration_s: 60.0,
                exits: alloc::vec![exit(Measure::Weight, Op::Gte, 20.0)],
            },
        ],
    }
}
