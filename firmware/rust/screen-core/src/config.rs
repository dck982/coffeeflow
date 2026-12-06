//! Configuration utilisateur persistante : réglages globaux et profil
//! d'infusion, valeurs par défaut, validation, bornes, blob NVS (schéma 15)
//! et migrations des schémas 1 à 14.
//!
//! Les calibrations machine ne passent ni par NVS ni par `/config` : elles
//! sont compilées dans [`crate::calibration`].
//!
//! Le stockage est abstrait par [`ConfigStore`] : deux emplacements
//! transactionnels `a` et `b` (blobs de l'ordre de 650 octets, espace de noms
//! NVS `ui`), écrits en alternance. L'écriture est synchrone parce que
//! `/config` doit pouvoir répondre `500 storage` sans avoir rien modifié.

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

pub const CONFIG_SCHEMA_VERSION: u16 = 15;
pub const MAXIMUM_BREW_PREHEAT_TIME_S: f32 = 15.0;
pub const BREW_TEMPERATURE_TOLERANCE_C: f32 = 1.0;
/// Plancher de la commande de pompe en infusion. 15 % = 375 tr/min,
/// 2,25 ml/s, sous la fuite interne de la MPB015 à 9 bar (≈ 5,3 ml/s) : la
/// régulation peut abaisser la pression même sur un panier aveugle, et la
/// commande reste au-dessus des 300 tr/min (12 %) sous lesquels les capteurs
/// désarment leur détection de défaut du tachymètre. Cette borne est
/// distincte des puissances de remplissage et de purge.
pub const MINIMUM_BREW_PUMP_PCT: u8 = 15;

/// Bornes et pas de la validation, exposés pour que l'UI les partage.
pub mod bounds {
    /// Poids cible réglé à l'écran, en grammes.
    pub const TARGET_WEIGHT_G: (f32, f32, f32) = (10.0, 100.0, 0.5);
    /// Avance de l'arrêt de la pompe sur le poids cible, en grammes.
    pub const STOP_LEAD_G: (f32, f32, f32) = (0.0, 20.0, 0.5);
    pub const BREW_PREHEAT_TIME_S: (f32, f32, f32) = (0.0, super::MAXIMUM_BREW_PREHEAT_TIME_S, 0.5);
    /// Plafond de la pompe en infusion, en pourcents.
    pub const BREW_PUMP_MAX_PCT: (u8, u8, u8) = (super::MINIMUM_BREW_PUMP_PCT, 100, 5);
    /// Pas de 1 % : les essais au banc cherchent le palier entre deux marches.
    pub const PURGE_PUMP_PCT: (u8, u8, u8) = (20, 100, 1);
    pub const PURGE_MAX_S: (u16, u16, u16) = (5, 60, 5);
    pub const STANDBY_AFTER_S: (u16, u16, u16) = (300, 3600, 300);
}

/// Configuration effective (schéma 15) : les réglages de la machine et le
/// profil d'infusion, un seul.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub version: u16,
    pub revision: u32,
    pub heating_enabled: bool,
    pub brew_preheat_time_s: f32,
    /// Plafond de la pompe en infusion : au-delà, la pression monte à
    /// ≈ 25 bar/s et aucun réglage ne retient le pic sous 14 bar.
    pub brew_pump_max_pct: u8,
    pub purge_pump_pct: u8,
    pub purge_max_s: u16,
    /// Inactivité après laquelle l'écran passe au repos.
    pub standby_after_s: u16,
    /// Recherche et connexion BLE de la sonde SCACE. Désactivée par défaut :
    /// la sonde ne sert qu'aux campagnes de mesure.
    pub scace_enabled: bool,
    /// Profil d'infusion. Partagé (`Arc`, copie à l'écriture) : une `Config`
    /// reste peu coûteuse à copier.
    pub profile: Arc<brew::Profile>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: CONFIG_SCHEMA_VERSION,
            revision: 0,
            heating_enabled: true,
            brew_preheat_time_s: 2.5,
            brew_pump_max_pct: 60,
            purge_pump_pct: 100,
            purge_max_s: 20,
            standby_after_s: 1800,
            scace_enabled: false,
            profile: Arc::new(brew::default_profile()),
        }
    }
}

impl Config {
    /// Consigne de température de l'infusion : celle du profil.
    pub fn brew_temperature_c(&self) -> f32 {
        self.profile.temperature_c
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigStatus {
    Ok,
    VersionMismatch,
    StaleRevision,
    InvalidValue,
    StorageError,
    Busy,
}

/// Résultat d'une écriture de configuration ; `field` nomme la clé fautive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigResult {
    pub status: ConfigStatus,
    pub field: Option<&'static str>,
}

impl ConfigResult {
    pub const OK: Self = Self {
        status: ConfigStatus::Ok,
        field: None,
    };
    pub const fn new(status: ConfigStatus, field: &'static str) -> Self {
        Self {
            status,
            field: Some(field),
        }
    }
}

// --- Validation ------------------------------------------------------------

pub(crate) fn valid_step(value: f32, (min, max, step): (f32, f32, f32)) -> bool {
    if !value.is_finite() || value < min || value > max {
        return false;
    }
    let scaled = (value - min) / step;
    libm::fabsf(scaled - libm::roundf(scaled)) < 0.001
}

fn valid_pct(value: u8, (min, max, step): (u8, u8, u8)) -> bool {
    !(value < min || value > max || !value.is_multiple_of(step))
}

fn valid_pct16(value: u16, (min, max, step): (u16, u16, u16)) -> bool {
    !(value < min || value > max || !value.is_multiple_of(step))
}

/// Premier champ invalide, `None` si la configuration est valide.
pub fn validate(c: &Config) -> Option<&'static str> {
    use bounds as b;
    if c.version != CONFIG_SCHEMA_VERSION {
        return Some("version");
    }
    if !valid_step(c.brew_preheat_time_s, b::BREW_PREHEAT_TIME_S) {
        return Some("heating.brew_preheat_time_s");
    }
    if !valid_pct(c.brew_pump_max_pct, b::BREW_PUMP_MAX_PCT) {
        return Some("brew.pump_max_pct");
    }
    if !valid_pct(c.purge_pump_pct, b::PURGE_PUMP_PCT) {
        return Some("purge.pump_pct");
    }
    if !valid_pct16(c.purge_max_s, b::PURGE_MAX_S) {
        return Some("purge.max_s");
    }
    if !valid_pct16(c.standby_after_s, b::STANDBY_AFTER_S) {
        return Some("ui.standby_after_s");
    }
    if c.profile.validate().is_err() {
        return Some("profile");
    }
    None
}

// --- Réglages du profil modifiables à l'écran ---------------------------------

/// Profil dont le poids cible vaut `grams` : chaque condition égale à
/// l'ancien poids cible est remplacée (`weight` par `grams`, `ratio` par
/// `grams` ÷ dose) ; les autres conditions au poids ne bougent pas. `None` si
/// `grams` est hors des bornes de l'écran, ou si le résultat n'est pas un
/// profil valide.
pub fn profile_with_target_weight(profile: &brew::Profile, grams: f32) -> Option<brew::Profile> {
    use brew::Measure;
    if !valid_step(grams, bounds::TARGET_WEIGHT_G) {
        return None;
    }
    let old = profile.target_weight_g()?;
    // Un ratio arrondi au centième déplace le poids qu'il porte de moins d'un
    // demi-centième de dose.
    let tolerance = 0.05 + 0.005 * profile.dose_g.unwrap_or(0.0);
    let mut next = profile.clone();
    for exit in next.phases.iter_mut().flat_map(|p| p.exits.iter_mut()) {
        match exit.measure {
            Measure::Weight if libm::fabsf(exit.value - old) <= tolerance => {
                exit.value = grams;
            }
            Measure::Ratio => {
                let dose = profile.dose_g?;
                if libm::fabsf(exit.value * dose - old) <= tolerance {
                    exit.value = libm::roundf(grams / dose * 100.0) / 100.0;
                }
            }
            _ => {}
        }
    }
    next.validate().ok()?;
    Some(next)
}

/// Profil dont l'anticipation d'arrêt vaut `grams` ; `None` hors des bornes.
pub fn profile_with_stop_lead(profile: &brew::Profile, grams: f32) -> Option<brew::Profile> {
    if !valid_step(grams, bounds::STOP_LEAD_G) {
        return None;
    }
    let mut next = profile.clone();
    next.stop_lead_g = grams;
    next.validate().ok()?;
    Some(next)
}

// --- Disposition des blobs NVS ---------------------------------------------

const MAGIC: u32 = 0x4346_4731; // CFG1

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ty {
    U8,
    U16,
    U32,
    F32,
    Bool,
}

impl Ty {
    const fn size(self) -> usize {
        match self {
            Self::U8 | Self::Bool => 1,
            Self::U16 => 2,
            Self::U32 | Self::F32 => 4,
        }
    }
}

use Ty::{Bool, F32, U8, U16, U32};

/// Un champ d'un blob : nom (celui de `Config` pour le schéma courant),
/// type C.
type Field = (&'static str, Ty);

// Le schéma 15 : les réglages globaux, puis le profil unique codé par le crate
// `brew` (`PROFILE_BLOB_LEN` octets), puis la somme de contrôle.
const V15: &[Field] = &[
    ("version", U16),
    ("revision", U32),
    ("heating_enabled", Bool),
    ("brew_preheat_time_s", F32),
    ("brew_pump_max_pct", U8),
    ("purge_pump_pct", U8),
    ("purge_max_s", U16),
    ("standby_after_s", U16),
    ("scace_enabled", Bool),
];

/// Nombre d'enregistrements de profil et taille des textes des schémas 11 à 14.
const LEGACY_MAX_PROFILES: usize = 4;
const LEGACY_TEXT_BYTES: usize = 32;

// Les schémas 13 et 14 ne gardent dans la structure que la machine et le choix du
// profil ; les réglages d'infusion sont dans les enregistrements de profil
// qui suivent (voir `PROFILE_FIELDS`).
const V14: &[Field] = &[
    ("version", U16),
    ("revision", U32),
    ("heating_enabled", Bool),
    ("purge_pump_pct", U8),
    ("purge_max_s", U16),
    ("standby_after_s", U16),
    ("scace_enabled", Bool),
    ("active_profile", U8),
    ("profile_count", U8),
];

/// Un enregistrement de profil du schéma 14 : le nom puis le panier
/// (`LEGACY_TEXT_BYTES` octets chacun, complétés par des zéros), puis ces
/// champs. Quatre enregistrements suivent la structure de la machine ; ceux
/// au-delà de `profile_count` sont à zéro.
const PROFILE_FIELDS: &[Field] = &[
    ("name_len", U8),
    ("basket_len", U8),
    ("brew_pump_pct", U8),
    ("filling_pump_pct", U8),
    ("preinfusion_mode", U8),
    ("preinfusion_pump_pct", U8),
    ("target_time_s", U16),
    ("filling_time_s", U16),
    ("preinfusion_time_s", U16),
    ("dose_g", F32),
    ("target_weight_g", F32),
    ("target_pressure_bar", F32),
    ("brew_temperature_c", F32),
    ("brew_preheat_time_s", F32),
    ("filling_pressure_bar", F32),
    ("stop_lead_g", F32),
    ("target_flow_g_s", F32),
];

// Le schéma 13 : la même structure de machine, des enregistrements de
// profil sans la cible de débit (également ceux du schéma 12).
const V13: &[Field] = V14;

/// Un enregistrement de profil des schémas 12 et 13.
const PROFILE_FIELDS_V13: &[Field] = &[
    ("name_len", U8),
    ("basket_len", U8),
    ("brew_pump_pct", U8),
    ("filling_pump_pct", U8),
    ("preinfusion_mode", U8),
    ("preinfusion_pump_pct", U8),
    ("target_time_s", U16),
    ("filling_time_s", U16),
    ("preinfusion_time_s", U16),
    ("dose_g", F32),
    ("target_weight_g", F32),
    ("target_pressure_bar", F32),
    ("brew_temperature_c", F32),
    ("brew_preheat_time_s", F32),
    ("filling_pressure_bar", F32),
    ("stop_lead_g", F32),
];

// Le schéma 12 : la machine avec le délai d'assombrissement de l'écran, les
// mêmes enregistrements de profil.
const V12: &[Field] = &[
    ("version", U16),
    ("revision", U32),
    ("heating_enabled", Bool),
    ("purge_pump_pct", U8),
    ("purge_max_s", U16),
    ("dim_after_s", U16),
    ("standby_after_s", U16),
    ("scace_enabled", Bool),
    ("active_profile", U8),
    ("profile_count", U8),
];

// Le schéma 11 : la même structure de machine, des enregistrements de profil
// avec la rampe de fin d'infusion.
const V11: &[Field] = V12;

/// Un enregistrement de profil du schéma 11.
const PROFILE_FIELDS_V11: &[Field] = &[
    ("name_len", U8),
    ("basket_len", U8),
    ("brew_pump_pct", U8),
    ("filling_pump_pct", U8),
    ("preinfusion_mode", U8),
    ("preinfusion_pump_pct", U8),
    ("rampdown_mode", U8),
    ("target_time_s", U16),
    ("filling_time_s", U16),
    ("preinfusion_time_s", U16),
    ("dose_g", F32),
    ("target_weight_g", F32),
    ("target_pressure_bar", F32),
    ("brew_temperature_c", F32),
    ("brew_preheat_time_s", F32),
    ("filling_pressure_bar", F32),
    ("rampdown_lead_time_s", F32),
    ("rampdown_lead_weight_g", F32),
    ("rampdown_pressure_drop_bar", F32),
];

// Le schéma 10 : un seul jeu de réglages, sans profils.
const V10: &[Field] = &[
    ("version", U16),
    ("revision", U32),
    ("target_weight_g", F32),
    ("target_time_s", U16),
    ("target_pressure_bar", F32),
    ("brew_temperature_c", F32),
    ("heating_enabled", Bool),
    ("brew_preheat_time_s", F32),
    ("filling_time_s", U16),
    ("filling_pressure_bar", F32),
    ("filling_pump_pct", U8),
    ("preinfusion_mode", U8),
    ("preinfusion_time_s", U16),
    ("preinfusion_pump_pct", U8),
    ("rampdown_mode", U8),
    ("rampdown_lead_time_s", F32),
    ("rampdown_lead_weight_g", F32),
    ("rampdown_pressure_drop_bar", F32),
    ("brew_pump_pct", U8),
    ("purge_pump_pct", U8),
    ("purge_max_s", U16),
    ("dim_after_s", U16),
    ("standby_after_s", U16),
    ("scace_enabled", Bool),
];

// Le schéma 9 est le schéma 10 sans l'interrupteur de la sonde SCACE.
const V9: &[Field] = &[
    ("version", U16),
    ("revision", U32),
    ("target_weight_g", F32),
    ("target_time_s", U16),
    ("target_pressure_bar", F32),
    ("brew_temperature_c", F32),
    ("heating_enabled", Bool),
    ("brew_preheat_time_s", F32),
    ("filling_time_s", U16),
    ("filling_pressure_bar", F32),
    ("filling_pump_pct", U8),
    ("preinfusion_mode", U8),
    ("preinfusion_time_s", U16),
    ("preinfusion_pump_pct", U8),
    ("rampdown_mode", U8),
    ("rampdown_lead_time_s", F32),
    ("rampdown_lead_weight_g", F32),
    ("rampdown_pressure_drop_bar", F32),
    ("brew_pump_pct", U8),
    ("purge_pump_pct", U8),
    ("purge_max_s", U16),
    ("dim_after_s", U16),
    ("standby_after_s", U16),
];

// Le schéma 8 : montée relative de pression au lieu de la cible absolue.
const V8: &[Field] = &[
    ("version", U16),
    ("revision", U32),
    ("target_weight_g", F32),
    ("target_time_s", U16),
    ("target_pressure_bar", F32),
    ("brew_temperature_c", F32),
    ("heating_enabled", Bool),
    ("brew_preheat_time_s", F32),
    ("filling_time_s", U16),
    ("filling_pressure_rise_bar", F32),
    ("filling_pump_pct", U8),
    ("preinfusion_mode", U8),
    ("preinfusion_time_s", U16),
    ("preinfusion_pump_pct", U8),
    ("rampdown_mode", U8),
    ("rampdown_lead_time_s", F32),
    ("rampdown_lead_weight_g", F32),
    ("rampdown_pressure_drop_bar", F32),
    ("brew_pump_pct", U8),
    ("purge_pump_pct", U8),
    ("purge_max_s", U16),
    ("dim_after_s", U16),
    ("standby_after_s", U16),
];

// Le schéma 7 a encore la pression de pré-infusion et la cible absolue de
// remplissage.
const V7: &[Field] = &[
    ("version", U16),
    ("revision", U32),
    ("target_weight_g", F32),
    ("target_time_s", U16),
    ("target_pressure_bar", F32),
    ("brew_temperature_c", F32),
    ("heating_enabled", Bool),
    ("brew_preheat_time_s", F32),
    ("filling_time_s", U16),
    ("filling_pressure_target_bar", F32),
    ("filling_pump_pct", U8),
    ("preinfusion_mode", U8),
    ("preinfusion_time_s", U16),
    ("preinfusion_pressure_bar", F32),
    ("preinfusion_pump_pct", U8),
    ("rampdown_mode", U8),
    ("rampdown_lead_time_s", F32),
    ("rampdown_lead_weight_g", F32),
    ("rampdown_pressure_drop_bar", F32),
    ("brew_pump_pct", U8),
    ("purge_pump_pct", U8),
    ("purge_max_s", U16),
    ("dim_after_s", U16),
    ("standby_after_s", U16),
];

// Le schéma 6 n'a pas la précharge d'infusion.
const V6: &[Field] = &[
    ("version", U16),
    ("revision", U32),
    ("target_weight_g", F32),
    ("target_time_s", U16),
    ("target_pressure_bar", F32),
    ("brew_temperature_c", F32),
    ("heating_enabled", Bool),
    ("filling_time_s", U16),
    ("filling_pressure_target_bar", F32),
    ("filling_pump_pct", U8),
    ("preinfusion_mode", U8),
    ("preinfusion_time_s", U16),
    ("preinfusion_pressure_bar", F32),
    ("preinfusion_pump_pct", U8),
    ("rampdown_mode", U8),
    ("rampdown_lead_time_s", F32),
    ("rampdown_lead_weight_g", F32),
    ("rampdown_pressure_drop_bar", F32),
    ("brew_pump_pct", U8),
    ("purge_pump_pct", U8),
    ("purge_max_s", U16),
    ("dim_after_s", U16),
    ("standby_after_s", U16),
];

// Le schéma 5 n'a pas la chauffe.
const V5: &[Field] = &[
    ("version", U16),
    ("revision", U32),
    ("target_weight_g", F32),
    ("target_time_s", U16),
    ("target_pressure_bar", F32),
    ("filling_time_s", U16),
    ("filling_pressure_target_bar", F32),
    ("filling_pump_pct", U8),
    ("preinfusion_mode", U8),
    ("preinfusion_time_s", U16),
    ("preinfusion_pressure_bar", F32),
    ("preinfusion_pump_pct", U8),
    ("rampdown_mode", U8),
    ("rampdown_lead_time_s", F32),
    ("rampdown_lead_weight_g", F32),
    ("rampdown_pressure_drop_bar", F32),
    ("brew_pump_pct", U8),
    ("purge_pump_pct", U8),
    ("purge_max_s", U16),
    ("dim_after_s", U16),
    ("standby_after_s", U16),
];

// Le schéma 4 ne mémorisait pas la pression d'infusion.
const V4: &[Field] = &[
    ("version", U16),
    ("revision", U32),
    ("target_weight_g", F32),
    ("target_time_s", U16),
    ("filling_time_s", U16),
    ("filling_pressure_target_bar", F32),
    ("filling_pump_pct", U8),
    ("preinfusion_mode", U8),
    ("preinfusion_time_s", U16),
    ("preinfusion_pressure_bar", F32),
    ("preinfusion_pump_pct", U8),
    ("rampdown_mode", U8),
    ("rampdown_lead_time_s", F32),
    ("rampdown_lead_weight_g", F32),
    ("rampdown_pressure_drop_bar", F32),
    ("brew_pump_pct", U8),
    ("purge_pump_pct", U8),
    ("purge_max_s", U16),
    ("dim_after_s", U16),
    ("standby_after_s", U16),
];

// Le schéma 3 : écart relatif de pression au lieu de la cible absolue.
const V3: &[Field] = &[
    ("version", U16),
    ("revision", U32),
    ("target_weight_g", F32),
    ("target_time_s", U16),
    ("filling_time_s", U16),
    ("filling_pressure_delta_bar", F32),
    ("filling_pump_pct", U8),
    ("preinfusion_mode", U8),
    ("preinfusion_time_s", U16),
    ("preinfusion_pressure_bar", F32),
    ("preinfusion_pump_pct", U8),
    ("rampdown_mode", U8),
    ("rampdown_lead_time_s", F32),
    ("rampdown_lead_weight_g", F32),
    ("rampdown_pressure_drop_bar", F32),
    ("brew_pump_pct", U8),
    ("purge_pump_pct", U8),
    ("purge_max_s", U16),
    ("dim_after_s", U16),
    ("standby_after_s", U16),
];

const V2: &[Field] = &[
    ("version", U16),
    ("revision", U32),
    ("target_weight_g", F32),
    ("target_time_s", U16),
    ("preinfusion_mode", U8),
    ("preinfusion_time_s", U16),
    ("preinfusion_pressure_bar", F32),
    ("preinfusion_pump_pct", U8),
    ("rampdown_mode", U8),
    ("rampdown_lead_time_s", F32),
    ("rampdown_lead_weight_g", F32),
    ("rampdown_pressure_drop_bar", F32),
    ("brew_pump_pct", U8),
    ("purge_pump_pct", U8),
    ("purge_max_s", U16),
    ("dim_after_s", U16),
    ("standby_after_s", U16),
];

// Le schéma 1 a la même disposition que le 2 ; son mode (temps ou pression)
// devient toujours une échéance en temps.
const V1: &[Field] = V2;

/// Position des champs et taille d'un blob, comme le compilateur C les
/// dispose : alignement naturel, structure alignée sur 4.
struct Layout {
    offsets: Vec<usize>,
    /// Taille des champs, complétée à 4 : le profil commence juste après.
    fields_size: usize,
    /// Taille de la structure de configuration : les champs puis le ou les
    /// profils.
    config_size: usize,
}

/// Taille d'un enregistrement de profil dans le blob.
fn profile_record_size(profile_fields: &[Field]) -> usize {
    2 * LEGACY_TEXT_BYTES + Layout::of(profile_fields).fields_size
}

impl Layout {
    /// Disposition d'un schéma à profils : la machine et quatre
    /// enregistrements de profil.
    fn with_profiles(fields: &[Field], profile_fields: &[Field]) -> Self {
        let mut layout = Self::of(fields);
        layout.config_size += LEGACY_MAX_PROFILES * profile_record_size(profile_fields);
        layout
    }

    /// Disposition du schéma courant : les champs, puis le profil codé.
    fn current() -> Self {
        let mut layout = Self::of(V15);
        layout.config_size += brew::PROFILE_BLOB_LEN;
        layout
    }

    fn of(fields: &[Field]) -> Self {
        let mut offsets = Vec::with_capacity(fields.len());
        let mut at = 0usize;
        for (_, ty) in fields {
            let size = ty.size();
            at = at.div_ceil(size) * size;
            offsets.push(at);
            at += size;
        }
        let fields_size = at.div_ceil(4) * 4;
        Self {
            offsets,
            fields_size,
            config_size: fields_size,
        }
    }

    /// Octet du `magic` : 0 ; de la configuration : 4 ; de la somme de
    /// contrôle : juste après la configuration.
    fn checksum_offset(&self) -> usize {
        4 + self.config_size
    }

    fn blob_size(&self) -> usize {
        self.checksum_offset() + 4
    }
}

fn fnv1a(bytes: &[u8]) -> u32 {
    let mut result: u32 = 2_166_136_261;
    for &b in bytes {
        result = (result ^ u32::from(b)).wrapping_mul(16_777_619);
    }
    result
}

fn read_u32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

/// Valeurs lues d'un blob, par nom de champ.
struct Raw {
    fields: &'static [Field],
    values: Vec<f64>,
}

impl Raw {
    fn get(&self, name: &str) -> Option<f64> {
        self.fields
            .iter()
            .position(|(n, _)| *n == name)
            .map(|i| self.values[i])
    }
}

/// Lit un blob de la forme `fields` ; `None` si la taille, la magie, la
/// version ou la somme de contrôle ne correspondent pas.
fn decode_blob(
    bytes: &[u8],
    fields: &'static [Field],
    layout: &Layout,
    version: u16,
) -> Option<Raw> {
    if bytes.len() != layout.blob_size() || read_u32(bytes, 0) != MAGIC {
        return None;
    }
    if read_u32(bytes, layout.checksum_offset()) != fnv1a(&bytes[..layout.checksum_offset()]) {
        return None;
    }
    let mut values = Vec::with_capacity(fields.len());
    for ((_, ty), offset) in fields.iter().zip(&layout.offsets) {
        let at = 4 + offset;
        values.push(read_value(bytes, at, *ty));
    }
    let raw = Raw { fields, values };
    if raw.get("version") != Some(f64::from(version)) {
        return None;
    }
    Some(raw)
}
fn config_value(c: &Config, name: &str) -> f64 {
    match name {
        "version" => f64::from(c.version),
        "revision" => f64::from(c.revision),
        "heating_enabled" => f64::from(u8::from(c.heating_enabled)),
        "brew_preheat_time_s" => f64::from(c.brew_preheat_time_s),
        "brew_pump_max_pct" => f64::from(c.brew_pump_max_pct),
        "purge_pump_pct" => f64::from(c.purge_pump_pct),
        "purge_max_s" => f64::from(c.purge_max_s),
        "standby_after_s" => f64::from(c.standby_after_s),
        "scace_enabled" => f64::from(u8::from(c.scace_enabled)),
        _ => 0.0,
    }
}

/// Écrit `value` à `at` selon `ty`.
fn write_value(out: &mut [u8], at: usize, ty: Ty, value: f64) {
    match ty {
        Ty::U8 | Ty::Bool => out[at] = value as u8,
        Ty::U16 => out[at..at + 2].copy_from_slice(&(value as u16).to_le_bytes()),
        Ty::U32 => out[at..at + 4].copy_from_slice(&(value as u32).to_le_bytes()),
        Ty::F32 => out[at..at + 4].copy_from_slice(&(value as f32).to_le_bytes()),
    }
}

/// Lit la valeur de type `ty` à `at`.
fn read_value(bytes: &[u8], at: usize, ty: Ty) -> f64 {
    match ty {
        Ty::U8 | Ty::Bool => f64::from(bytes[at]),
        Ty::U16 => f64::from(u16::from_le_bytes([bytes[at], bytes[at + 1]])),
        Ty::U32 => f64::from(read_u32(bytes, at)),
        Ty::F32 => f64::from(f32::from_bits(read_u32(bytes, at))),
    }
}

/// Blob NVS du schéma 15 : magie, structure des réglages globaux (avec le
/// remplissage du compilateur C, à zéro), profil codé par `brew`, somme de
/// contrôle FNV-1a de tout ce qui précède.
pub fn encode_blob(config: &Config) -> Vec<u8> {
    let layout = Layout::current();
    let mut out = vec![0u8; layout.blob_size()];
    out[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    for ((name, ty), offset) in V15.iter().zip(&layout.offsets) {
        write_value(&mut out, 4 + offset, *ty, config_value(config, name));
    }
    let at = 4 + layout.fields_size;
    out[at..at + brew::PROFILE_BLOB_LEN].copy_from_slice(&brew::encode(&config.profile));
    let cs = fnv1a(&out[..layout.checksum_offset()]);
    let cs_at = layout.checksum_offset();
    out[cs_at..cs_at + 4].copy_from_slice(&cs.to_le_bytes());
    out
}

/// Taille du blob du schéma 15, en octets.
pub fn blob_size() -> usize {
    Layout::current().blob_size()
}

/// Réglages repris d'un schéma antérieur : tout ce qui n'est pas propre au
/// profil. Les réglages d'infusion que le profil remplace disparaissent,
/// sauf la précharge et le plafond de la pompe, repris du profil actif.
#[derive(Debug, Clone, Copy)]
struct Legacy {
    revision: u32,
    heating_enabled: bool,
    brew_preheat_time_s: f32,
    brew_pump_pct: u8,
    purge_pump_pct: u8,
    purge_max_s: u16,
    standby_after_s: u16,
    scace_enabled: bool,
}

impl Default for Legacy {
    fn default() -> Self {
        Self {
            revision: 0,
            heating_enabled: true,
            brew_preheat_time_s: 2.5,
            brew_pump_pct: 100,
            purge_pump_pct: 100,
            purge_max_s: 20,
            standby_after_s: 1800,
            scace_enabled: false,
        }
    }
}

impl Legacy {
    fn set(&mut self, name: &str, v: f64) {
        match name {
            "revision" => self.revision = v as u32,
            "heating_enabled" => self.heating_enabled = v != 0.0,
            "brew_preheat_time_s" => self.brew_preheat_time_s = v as f32,
            "brew_pump_pct" => self.brew_pump_pct = v as u8,
            "purge_pump_pct" => self.purge_pump_pct = v as u8,
            "purge_max_s" => self.purge_max_s = v as u16,
            "standby_after_s" => self.standby_after_s = v as u16,
            "scace_enabled" => self.scace_enabled = v != 0.0,
            _ => {}
        }
    }

    /// Configuration courante : les réglages globaux, le profil par défaut.
    /// La précharge et le plafond de pompe sont ramenés sur leur pas.
    fn into_config(self) -> Config {
        use bounds as b;
        let preheat = libm::roundf(self.brew_preheat_time_s * 2.0) / 2.0;
        let pump_step = f32::from(b::BREW_PUMP_MAX_PCT.2);
        let pump = libm::roundf(f32::from(self.brew_pump_pct) / pump_step) * pump_step;
        Config {
            revision: self.revision,
            heating_enabled: self.heating_enabled,
            brew_preheat_time_s: preheat.clamp(b::BREW_PREHEAT_TIME_S.0, b::BREW_PREHEAT_TIME_S.1),
            brew_pump_max_pct: (pump as u8).clamp(b::BREW_PUMP_MAX_PCT.0, b::BREW_PUMP_MAX_PCT.1),
            purge_pump_pct: self.purge_pump_pct,
            purge_max_s: self.purge_max_s,
            standby_after_s: self.standby_after_s,
            scace_enabled: self.scace_enabled,
            ..Config::default()
        }
    }
}

fn set_field(c: &mut Config, name: &str, v: f64) {
    match name {
        "revision" => c.revision = v as u32,
        "heating_enabled" => c.heating_enabled = v != 0.0,
        "brew_preheat_time_s" => c.brew_preheat_time_s = v as f32,
        "brew_pump_max_pct" => c.brew_pump_max_pct = v as u8,
        "purge_pump_pct" => c.purge_pump_pct = v as u8,
        "purge_max_s" => c.purge_max_s = v as u16,
        "standby_after_s" => c.standby_after_s = v as u16,
        "scace_enabled" => c.scace_enabled = v != 0.0,
        _ => {}
    }
}

/// Champs repris d'un ancien schéma, dans le sens du C++ : tout ce qui n'est
/// pas listé reprend sa valeur par défaut. Les réglages d'infusion passent au
/// profil et ne sont pas repris ; seul le plafond de la pompe (`brew_pump_pct`)
/// et la précharge restent.
fn migrated_fields(version: u16) -> &'static [&'static str] {
    const FROM_V2: &[&str] = &[
        "revision",
        "brew_pump_pct",
        "purge_pump_pct",
        "purge_max_s",
        "standby_after_s",
    ];
    // Le schéma 6 ajoute la chauffe.
    const FROM_V6: &[&str] = &[
        "revision",
        "heating_enabled",
        "brew_pump_pct",
        "purge_pump_pct",
        "purge_max_s",
        "standby_after_s",
    ];
    // Le schéma 7 ajoute la précharge d'infusion.
    const FROM_V7: &[&str] = &[
        "revision",
        "heating_enabled",
        "brew_preheat_time_s",
        "brew_pump_pct",
        "purge_pump_pct",
        "purge_max_s",
        "standby_after_s",
    ];
    // Le schéma 10 ajoute l'interrupteur de la sonde SCACE.
    const FROM_V10: &[&str] = &[
        "revision",
        "heating_enabled",
        "brew_preheat_time_s",
        "brew_pump_pct",
        "purge_pump_pct",
        "purge_max_s",
        "standby_after_s",
        "scace_enabled",
    ];
    match version {
        10 => FROM_V10,
        7..=9 => FROM_V7,
        6 => FROM_V6,
        _ => FROM_V2,
    }
}

/// Convertit un blob d'un ancien schéma (1 à 10, sans profils) en
/// configuration courante.
fn migrate(version: u16, raw: &Raw) -> Config {
    let mut legacy = Legacy::default();
    for name in migrated_fields(version) {
        if let Some(value) = raw.get(name) {
            legacy.set(name, value);
        }
    }
    legacy.into_config()
}

// --- Stockage ----------------------------------------------------------------

/// Emplacement transactionnel : les écritures alternent pour qu'une coupure
/// ne perde jamais la dernière configuration valide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    A,
    B,
}

impl Slot {
    /// Clé NVS (espace de noms [`NVS_NAMESPACE`]).
    pub const fn key(self) -> &'static str {
        match self {
            Self::A => "a",
            Self::B => "b",
        }
    }
}

pub const NVS_NAMESPACE: &str = "ui";

/// Accès synchrone aux deux blobs NVS.
///
/// `write_slot` doit attendre la validation durable avant de répondre : le
/// cœur ne publie la nouvelle configuration qu'après ce succès. L'adaptateur
/// matériel peut déléguer l'écriture à un service sur l'autre cœur, puis
/// attendre son acquittement avec les interruptions actives. Il ne doit pas
/// maintenir de section critique ni de verrou de flash durant cette attente.
/// Les modifications sont refusées pendant l'infusion et la purge.
pub trait ConfigStore {
    /// Blob complet de l'emplacement, `None` s'il n'existe pas.
    fn read_slot(&mut self, slot: Slot) -> Option<Vec<u8>>;
    /// Écrit et valide le blob ; `false` en cas d'erreur NVS.
    fn write_slot(&mut self, slot: Slot, blob: &[u8]) -> bool;
    /// Calibration de la cellule de charge (voir
    /// [`crate::scale_cell::Calibration`]), `None` si jamais écrite. Hors des
    /// emplacements A/B : la configuration ne change pas de schéma.
    fn read_scale_calibration(&mut self) -> Option<Vec<u8>> {
        None
    }
    /// Écrit et valide la calibration ; `false` en cas d'erreur NVS.
    fn write_scale_calibration(&mut self, _blob: &[u8]) -> bool {
        false
    }
}

/// Stockage en mémoire (tests, simulateur).
#[derive(Debug, Clone, Default)]
pub struct MemoryConfigStore {
    pub a: Option<Vec<u8>>,
    pub b: Option<Vec<u8>>,
    /// Si vrai, toute écriture échoue.
    pub fail_writes: bool,
    pub writes: u32,
    /// Calibration de la cellule de charge.
    pub scale: Option<Vec<u8>>,
}

impl ConfigStore for MemoryConfigStore {
    fn read_slot(&mut self, slot: Slot) -> Option<Vec<u8>> {
        match slot {
            Slot::A => self.a.clone(),
            Slot::B => self.b.clone(),
        }
    }

    fn write_slot(&mut self, slot: Slot, blob: &[u8]) -> bool {
        if self.fail_writes {
            return false;
        }
        self.writes += 1;
        match slot {
            Slot::A => self.a = Some(blob.to_vec()),
            Slot::B => self.b = Some(blob.to_vec()),
        }
        true
    }

    fn read_scale_calibration(&mut self) -> Option<Vec<u8>> {
        self.scale.clone()
    }

    fn write_scale_calibration(&mut self, blob: &[u8]) -> bool {
        if self.fail_writes {
            return false;
        }
        self.scale = Some(blob.to_vec());
        true
    }
}

/// Lit un blob du schéma courant. Le second résultat dit que le profil codé
/// était invalide : le profil par défaut le remplace.
fn read_current(store: &mut dyn ConfigStore, slot: Slot) -> Option<(Config, bool)> {
    let bytes = store.read_slot(slot)?;
    let layout = Layout::current();
    let raw = decode_blob(&bytes, V15, &layout, CONFIG_SCHEMA_VERSION)?;
    let mut c = Config::default();
    for (name, _) in V15 {
        set_field(&mut c, name, raw.get(name).unwrap_or(0.0));
    }
    let at = 4 + layout.fields_size;
    let profile = brew::decode(&bytes[at..at + brew::PROFILE_BLOB_LEN])
        .ok()
        .filter(|profile| profile.validate().is_ok());
    let reset = profile.is_none();
    c.profile = Arc::new(profile.unwrap_or_else(brew::default_profile));
    Some((c, reset))
}

/// Lit un blob à profils (schéma 11 à 14) et en reprend les réglages
/// globaux ; la précharge et le plafond de pompe viennent du profil actif.
fn read_profiled(
    store: &mut dyn ConfigStore,
    slot: Slot,
    version: u16,
    fields: &'static [Field],
    profile_fields: &[Field],
) -> Option<Legacy> {
    let bytes = store.read_slot(slot)?;
    let layout = Layout::with_profiles(fields, profile_fields);
    let raw = decode_blob(&bytes, fields, &layout, version)?;
    let mut legacy = Legacy::default();
    for (name, _) in fields {
        legacy.set(name, raw.get(name).unwrap_or(0.0));
    }
    let count = raw.get("profile_count").unwrap_or(0.0) as usize;
    let active = raw.get("active_profile").unwrap_or(0.0) as usize;
    if count == 0 || count > LEGACY_MAX_PROFILES || active >= count {
        return None;
    }
    let record_size = profile_record_size(profile_fields);
    let at = 4 + layout.fields_size + active * record_size;
    let record = &bytes[at..at + record_size];
    let record_layout = Layout::of(profile_fields);
    for ((name, ty), offset) in profile_fields.iter().zip(&record_layout.offsets) {
        if matches!(*name, "brew_pump_pct" | "brew_preheat_time_s") {
            let value = read_value(record, 2 * LEGACY_TEXT_BYTES + offset, *ty);
            legacy.set(name, value);
        }
    }
    Some(legacy)
}

fn persist(store: &mut dyn ConfigStore, config: &Config) -> bool {
    let a = read_current(store, Slot::A);
    let b = read_current(store, Slot::B);
    let slot = match (&a, &b) {
        (None, _) => Slot::A,
        (Some((a, _)), Some((b, _))) if b.revision > a.revision => Slot::A,
        _ => Slot::B,
    };
    store.write_slot(slot, &encode_blob(config))
}

/// Ce que [`ConfigManager::init`] a trouvé et décidé.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LoadReport {
    /// Une configuration valide a été lue (courante ou migrée).
    pub found: bool,
    /// Elle venait d'un ancien schéma.
    pub migrated: bool,
    /// Le chauffage a été désactivé : une machine mise à jour ne doit pas
    /// chauffer avant un choix explicite.
    pub heating_disabled_by_migration: bool,
    /// Le plafond de pompe a été ramené dans la plage.
    pub normalized: bool,
    /// Le profil enregistré était invalide : le profil par défaut le
    /// remplace.
    pub profile_reset: bool,
    /// Une écriture de la configuration retenue a échoué.
    pub persist_failed: bool,
}

/// Configuration courante et sa persistance.
#[derive(Debug, Clone)]
pub struct ConfigManager {
    current: Config,
}

/// Meilleure des deux lectures : la plus récente révision.
fn newest<T>(a: Option<T>, b: Option<T>, revision: impl Fn(&T) -> u32) -> Option<T> {
    match (a, b) {
        (Some(a), Some(b)) => Some(if revision(&a) >= revision(&b) { a } else { b }),
        (Some(c), None) | (None, Some(c)) => Some(c),
        (None, None) => None,
    }
}

impl ConfigManager {
    /// Charge les deux emplacements : schéma courant d'abord, puis chaque
    /// ancien schéma du plus récent au plus ancien ; le premier qui a un
    /// emplacement valide gagne. Sans rien de valide, les défauts sont
    /// écrits avec la révision 1.
    pub fn init(store: &mut dyn ConfigStore) -> (Self, LoadReport) {
        let mut report = LoadReport::default();
        let mut selected = Config::default();

        let a = read_current(store, Slot::A);
        let b = read_current(store, Slot::B);
        if let Some((config, profile_reset)) = newest(a, b, |(c, _)| c.revision) {
            selected = config;
            report.found = true;
            report.profile_reset = profile_reset;
        }

        let mut require_heating_confirmation = false;
        if !report.found {
            // Les schémas 11 à 14 ont déjà des profils.
            const PROFILED: &[(u16, &[Field], &[Field])] = &[
                (14, V14, PROFILE_FIELDS),
                (13, V13, PROFILE_FIELDS_V13),
                (12, V12, PROFILE_FIELDS_V13),
                (11, V11, PROFILE_FIELDS_V11),
            ];
            for &(version, fields, profile_fields) in PROFILED {
                let a = read_profiled(store, Slot::A, version, fields, profile_fields);
                let b = read_profiled(store, Slot::B, version, fields, profile_fields);
                if let Some(legacy) = newest(a, b, |l| l.revision) {
                    selected = legacy.into_config();
                    report.found = true;
                    report.migrated = true;
                    break;
                }
            }
        }
        if !report.found {
            const LEGACY: &[(u16, &[Field])] = &[
                (10, V10),
                (9, V9),
                (8, V8),
                (7, V7),
                (6, V6),
                (5, V5),
                (4, V4),
                (3, V3),
                (2, V2),
                (1, V1),
            ];
            for &(version, fields) in LEGACY {
                let a = store
                    .read_slot(Slot::A)
                    .and_then(|bytes| decode_blob(&bytes, fields, &Layout::of(fields), version));
                let b = store
                    .read_slot(Slot::B)
                    .and_then(|bytes| decode_blob(&bytes, fields, &Layout::of(fields), version));
                let revision = |r: &Raw| r.get("revision").unwrap_or(0.0) as u32;
                if let Some(raw) = newest(a, b, revision) {
                    selected = migrate(version, &raw);
                    report.found = true;
                    report.migrated = true;
                    require_heating_confirmation = version <= 5;
                    break;
                }
            }
        }

        // Une machine mise à jour ne doit pas chauffer avant un choix
        // explicite. Une installation neuve conserve le défaut `true`.
        if require_heating_confirmation {
            selected.heating_enabled = false;
            report.heating_disabled_by_migration = true;
        }
        // Le plafond de pompe revient dans la plage.
        if selected.brew_pump_max_pct < MINIMUM_BREW_PUMP_PCT {
            selected.brew_pump_max_pct = MINIMUM_BREW_PUMP_PCT;
            report.normalized = report.found;
        }
        // La copie réparée doit l'emporter sur celle de l'autre emplacement.
        if report.profile_reset {
            selected.revision += 1;
        }
        if (report.migrated || report.normalized || report.profile_reset)
            && !persist(store, &selected)
        {
            report.persist_failed = true;
        }
        if !report.found {
            selected = Config {
                revision: 1,
                ..Config::default()
            };
            if !persist(store, &selected) {
                report.persist_failed = true;
            }
        }
        (Self { current: selected }, report)
    }

    /// Gestionnaire sans stockage (simulateur) : défauts, révision 1.
    pub fn with_defaults() -> Self {
        Self {
            current: Config {
                revision: 1,
                ..Config::default()
            },
        }
    }

    pub fn get(&self) -> &Config {
        &self.current
    }

    /// Valide, numérote (`révision + 1`), écrit puis remplace la
    /// configuration courante, tout ou rien.
    pub fn apply(
        &mut self,
        store: &mut dyn ConfigStore,
        candidate: &Config,
        expected_revision: u32,
    ) -> ConfigResult {
        let mut next = candidate.clone();
        let invalid = validate(&next);
        if next.version != CONFIG_SCHEMA_VERSION {
            return ConfigResult {
                status: ConfigStatus::VersionMismatch,
                field: invalid,
            };
        }
        if let Some(field) = invalid {
            return ConfigResult::new(ConfigStatus::InvalidValue, field);
        }
        if self.current.revision != expected_revision {
            return ConfigResult::new(ConfigStatus::StaleRevision, "revision");
        }
        next.revision = self.current.revision + 1;
        if !persist(store, &next) {
            return ConfigResult::new(ConfigStatus::StorageError, "nvs");
        }
        self.current = next;
        ConfigResult::OK
    }

    /// Remplace le profil (nouvelle révision), tout ou rien. Le profil gardé
    /// est celui que relirait la NVS : valeurs ramenées au pas du codage.
    /// Sans effet, ni écriture, s'il est identique à l'actuel.
    pub fn set_profile(
        &mut self,
        store: &mut dyn ConfigStore,
        profile: &brew::Profile,
    ) -> ConfigResult {
        if profile.validate().is_err() {
            return ConfigResult::new(ConfigStatus::InvalidValue, "profile");
        }
        let Ok(stored) = brew::decode(&brew::encode(profile)) else {
            return ConfigResult::new(ConfigStatus::InvalidValue, "profile");
        };
        if stored == *self.current.profile {
            return ConfigResult::OK;
        }
        let mut next = self.current.clone();
        next.profile = Arc::new(stored);
        next.revision = self.current.revision + 1;
        if !persist(store, &next) {
            return ConfigResult::new(ConfigStatus::StorageError, "nvs");
        }
        self.current = next;
        ConfigResult::OK
    }

    /// Remet les valeurs par défaut (nouvelle révision).
    pub fn reset(&mut self, store: &mut dyn ConfigStore) -> ConfigResult {
        let revision = self.current.revision;
        self.apply(store, &Config::default(), revision)
    }
}
