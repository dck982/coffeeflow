//! Documents JSON de `/config` (schéma 15) et de `/profile` : écriture de la
//! configuration, application d'un correctif partiel validé champ par champ,
//! lecture et écriture du profil.

use alloc::format;
use alloc::string::{String, ToString};

use brew::Profile;

use crate::config::Config;
use crate::json::Json;

/// Décimal de `/config` : deux décimales au plus, une au moins (`9.0`, `0.1`,
/// `0.05`).
fn config_decimal(value: f32) -> Json {
    let mut formatted = format!("{:.2}", f64::from(value));
    if formatted.len() > 1 && formatted.ends_with('0') {
        formatted.pop();
    }
    Json::Raw(formatted)
}

/// Document de `GET /config` : les réglages globaux. Le profil a sa route,
/// `/profile`.
pub fn encode_config(config: &Config) -> Json {
    let mut root = Json::object();
    root.push_number("version", f64::from(config.version));

    let mut heating = Json::object();
    heating.push_bool("enabled", config.heating_enabled);
    heating.push(
        "brew_preheat_time_s",
        config_decimal(config.brew_preheat_time_s),
    );
    root.push("heating", heating);

    let mut brew = Json::object();
    brew.push_number("pump_max_pct", f64::from(config.brew_pump_max_pct));
    root.push("brew", brew);

    let mut purge = Json::object();
    purge.push_number("pump_pct", f64::from(config.purge_pump_pct));
    purge.push_number("max_s", f64::from(config.purge_max_s));
    root.push("purge", purge);

    let mut ui = Json::object();
    ui.push_number("standby_after_s", f64::from(config.standby_after_s));
    root.push("ui", ui);

    let mut scace = Json::object();
    scace.push_bool("enabled", config.scace_enabled);
    root.push("scace", scace);
    root
}

/// Le profil dans son format JSON compact : corps de `GET /profile` et profil
/// copié dans une capture HF.
pub fn encode_profile(profile: &Profile) -> String {
    serde_json::to_string(profile).unwrap_or_default()
}

/// Profil lu d'un corps JSON, sans le valider : `Err` porte le message de la
/// lecture (clé inconnue, type faux, valeur manquante).
pub fn parse_profile(body: &[u8]) -> Result<Profile, String> {
    serde_json::from_slice(body).map_err(|error| error.to_string())
}

/// Chemin du champ fautif d'un profil refusé par la validation :
/// `phases[2].exits[0].value`.
pub fn profile_error_path(error: &brew::ValidationError) -> String {
    match (error.phase, error.exit) {
        (Some(phase), Some(exit)) => format!(
            "phases[{phase}].exits[{exit}].{}",
            error.field.strip_prefix("exits.").unwrap_or(error.field)
        ),
        (Some(phase), None) => format!("phases[{phase}].{}", error.field),
        _ => error.field.to_string(),
    }
}

// --- Conversions de nombres ---------------------------------------------------

fn integer_in(node: &Json, max: f64) -> Option<f64> {
    let value = node.as_f64()?;
    (value.is_finite() && value == libm::floor(value) && value >= 0.0 && value <= max)
        .then_some(value)
}

fn as_u16(node: &Json) -> Option<u16> {
    integer_in(node, 65535.0).map(|v| v as u16)
}

fn as_u8(node: &Json) -> Option<u8> {
    integer_in(node, 255.0).map(|v| v as u8)
}

fn as_float(node: &Json) -> Option<f32> {
    let value = node.as_f64()?;
    value.is_finite().then_some(value as f32)
}

/// Nom de champ tronqué à 47 octets, comme le tampon de 48 du C++.
fn field_name(name: &str) -> String {
    let mut end = name.len().min(47);
    while !name.is_char_boundary(end) {
        end -= 1;
    }
    name[..end].to_string()
}

/// Nom d'un champ inconnu ou fautif.
fn joined(parent: &str, key: &str) -> String {
    format!("{parent}.{key}")
}

/// Applique le correctif `root` sur `config` (le dernier doublon gagne). En
/// cas de refus, renvoie le nom du champ fautif (47 octets au plus).
pub fn apply_json_patch(root: &Json, config: &mut Config) -> Result<(), String> {
    patch(root, config).map_err(|field| field_name(&field))
}

fn patch(root: &Json, config: &mut Config) -> Result<(), String> {
    if !root.is_object() {
        return Err("version".to_string());
    }
    let version = root.get("version").ok_or_else(|| "version".to_string())?;
    config.version = as_u16(version).ok_or_else(|| "version".to_string())?;

    let Json::Object(pairs) = root else {
        return Err("version".to_string());
    };
    for (key, value) in pairs {
        match key.as_str() {
            "version" => {}
            "heating" => overlay(value, "heating", config, apply_heating_key)?,
            "brew" => overlay(value, "brew", config, apply_brew_key)?,
            "purge" => overlay(value, "purge", config, apply_purge_key)?,
            "ui" => overlay(value, "ui", config, apply_ui_key)?,
            "scace" => overlay(value, "scace", config, apply_scace_key)?,
            other => return Err(other.to_string()),
        }
    }
    Ok(())
}

type KeyApplier = fn(&str, &Json, &mut Config) -> Result<(), String>;

fn overlay(
    object: &Json,
    parent: &str,
    config: &mut Config,
    apply: KeyApplier,
) -> Result<(), String> {
    let Json::Object(pairs) = object else {
        return Err(parent.to_string());
    };
    for (key, value) in pairs {
        apply(key, value, config)?;
    }
    Ok(())
}

fn number_u16(value: &Json, field: &str, dest: &mut u16) -> Result<(), String> {
    *dest = as_u16(value).ok_or_else(|| field.to_string())?;
    Ok(())
}

fn number_u8(value: &Json, field: &str, dest: &mut u8) -> Result<(), String> {
    *dest = as_u8(value).ok_or_else(|| field.to_string())?;
    Ok(())
}

fn number_float(value: &Json, field: &str, dest: &mut f32) -> Result<(), String> {
    *dest = as_float(value).ok_or_else(|| field.to_string())?;
    Ok(())
}

fn boolean(value: &Json, field: &str, dest: &mut bool) -> Result<(), String> {
    *dest = value.as_bool().ok_or_else(|| field.to_string())?;
    Ok(())
}

fn apply_heating_key(key: &str, value: &Json, c: &mut Config) -> Result<(), String> {
    match key {
        "enabled" => boolean(value, "heating.enabled", &mut c.heating_enabled),
        "brew_preheat_time_s" => number_float(
            value,
            "heating.brew_preheat_time_s",
            &mut c.brew_preheat_time_s,
        ),
        _ => Err(joined("heating", key)),
    }
}

fn apply_brew_key(key: &str, value: &Json, c: &mut Config) -> Result<(), String> {
    match key {
        "pump_max_pct" => number_u8(value, "brew.pump_max_pct", &mut c.brew_pump_max_pct),
        _ => Err(joined("brew", key)),
    }
}

fn apply_purge_key(key: &str, value: &Json, c: &mut Config) -> Result<(), String> {
    match key {
        "pump_pct" => number_u8(value, "purge.pump_pct", &mut c.purge_pump_pct),
        "max_s" => number_u16(value, "purge.max_s", &mut c.purge_max_s),
        _ => Err(joined("purge", key)),
    }
}

fn apply_ui_key(key: &str, value: &Json, c: &mut Config) -> Result<(), String> {
    match key {
        "standby_after_s" => number_u16(value, "ui.standby_after_s", &mut c.standby_after_s),
        _ => Err(joined("ui", key)),
    }
}

fn apply_scace_key(key: &str, value: &Json, c: &mut Config) -> Result<(), String> {
    match key {
        "enabled" => boolean(value, "scace.enabled", &mut c.scace_enabled),
        _ => Err(joined("scace", key)),
    }
}
