//! Galette lue dans une capture haute fréquence. Deux lectures :
//!
//! - `TimePuck` rejoue l'infusion de la capture dans le temps, comme
//!   l'ancien simulateur Python : sert au calage de l'ancien régulateur ;
//! - `VolumePuck` indexe la résistance et le poids par le volume entré
//!   depuis le début du remplissage, pour des phases qui n'ont pas le temps
//!   de la capture (débits et durées du profil).

use std::path::{Path, PathBuf};

use crate::model::Pump;

/// Seuil de la première goutte, g.
pub const FIRST_DROP_G: f64 = 0.3;
const RESISTANCE_RANGE: (f64, f64) = (0.3, 60.0);
const GEAR_PUMP_MIN_FLOW: f64 = 0.05;
const VOLUME_RESISTANCE_RANGE: (f64, f64) = (0.03, 60.0);

/// Les douze infusions à la pompe à engrenage, de la première (15/11) à la
/// dernière du 20/11 à 14 h 27.
pub const GEAR_FIRST: &str = "261115-214106";
pub const GEAR_LAST: &str = "261120-142711";

pub fn clamp(value: f64, low: f64, high: f64) -> f64 {
    value.max(low).min(high)
}

pub fn interp(xs: &[f64], ys: &[f64], x: f64) -> f64 {
    if x <= xs[0] {
        return ys[0];
    }
    let last = xs.len() - 1;
    if x >= xs[last] {
        return ys[last];
    }
    let i = xs.partition_point(|&v| v <= x);
    let f = (x - xs[i - 1]) / (xs[i] - xs[i - 1]);
    ys[i - 1] + f * (ys[i] - ys[i - 1])
}

/// Pente de `ys` sur [x − half, x + half], tronquée aux bornes de la série.
pub fn window_slope(xs: &[f64], ys: &[f64], x: f64, half_s: f64) -> f64 {
    let lo = (x - half_s).max(xs[0]);
    let hi = (x + half_s).min(xs[xs.len() - 1]);
    if hi - lo < 1e-6 {
        return 0.0;
    }
    (interp(xs, ys, hi) - interp(xs, ys, lo)) / (hi - lo)
}

struct Sample {
    t_s: f64,
    pressure_bar: f64,
    weight_g: f64,
    volume_ml: f64,
    rpm: f64,
    mode: String,
}

pub struct Capture {
    pub name: String,
    samples: Vec<Sample>,
    pub target_pressure_bar: f64,
}

impl Capture {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let json: serde_json::Value =
            serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let list = json["samples"]
            .as_array()
            .ok_or_else(|| format!("{}: pas d'échantillons", path.display()))?;
        let num = |s: &serde_json::Value, key: &str| s[key].as_f64().unwrap_or(0.0);
        let samples = list
            .iter()
            .map(|s| Sample {
                t_s: num(s, "t_ms") / 1000.0,
                pressure_bar: num(s, "pressure_bar"),
                weight_g: num(s, "weight_g"),
                volume_ml: num(s, "volume_ml"),
                rpm: num(s, "pump_rpm"),
                mode: s["mode"].as_str().unwrap_or("").to_string(),
            })
            .collect();
        Ok(Self {
            name: path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default(),
            samples,
            target_pressure_bar: json["profile"]["brew"]["target_pressure_bar"]
                .as_f64()
                .unwrap_or(9.0),
        })
    }
}

/// Les captures d'infusion à la pompe à engrenage dans `dir`, par nom.
pub fn gear_captures(dir: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .filter(|p| {
            let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned());
            stem.is_some_and(|s| s.as_str() >= GEAR_FIRST && s.as_str() <= GEAR_LAST)
        })
        .filter(|p| is_brew(p))
        .collect();
    paths.sort();
    paths
}

fn is_brew(path: &Path) -> bool {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .is_some_and(|j| j["origin"] == "brew")
}

/// Galette rejouée dans le temps de l'infusion de la capture.
pub struct TimePuck {
    pub name: String,
    pub t_s: Vec<f64>,
    /// bar·s/ml sur le débit entrant.
    pub resistance: Vec<f64>,
    /// Volume retenu par la galette : entré moins poids.
    pub storage_ml: Vec<f64>,
    pub first_drop_s: f64,
    pub v_sat_ml: f64,
    pub start_bar: f64,
    pub start_rpm: f64,
    pub target_pressure_bar: f64,
}

impl TimePuck {
    /// La résistance vient du débit entrant (Digmesa moins compliance ×
    /// dP/dt), le stockage du poids décalé du retard de la balance.
    pub fn from_capture(cap: &Capture, pump: &Pump, scale_delay_s: f64) -> Result<Self, String> {
        let infusion: Vec<&Sample> = cap
            .samples
            .iter()
            .filter(|s| s.mode == "infusion")
            .collect();
        let first = infusion
            .first()
            .ok_or_else(|| format!("{} : aucun échantillon d'infusion", cap.name))?;
        let t: Vec<f64> = infusion.iter().map(|s| s.t_s - first.t_s).collect();
        let p: Vec<f64> = infusion.iter().map(|s| s.pressure_bar).collect();
        let w: Vec<f64> = infusion
            .iter()
            .map(|s| s.weight_g - first.weight_g)
            .collect();
        let v: Vec<f64> = infusion
            .iter()
            .map(|s| s.volume_ml - first.volume_ml)
            .collect();
        let c = pump.compliance_ml_per_bar;
        let p0 = p[0];
        let inflow: Vec<f64> = v.iter().zip(&p).map(|(v, p)| v - c * (p - p0)).collect();
        let drop_i = w
            .iter()
            .position(|&w| w >= FIRST_DROP_G)
            .unwrap_or(w.len() - 1);
        let first_drop_s = t[drop_i];
        let v_sat_ml = (interp(&t, &inflow, first_drop_s - scale_delay_s) - w[drop_i]).max(0.0);
        let resistance = t
            .iter()
            .zip(&p)
            .map(|(&ti, &pi)| {
                clamp(
                    pi / window_slope(&t, &inflow, ti, 0.75).max(GEAR_PUMP_MIN_FLOW),
                    RESISTANCE_RANGE.0,
                    RESISTANCE_RANGE.1,
                )
            })
            .collect();
        let storage_ml = (0..t.len())
            .map(|i| inflow[i] - interp(&t, &w, t[i] + scale_delay_s))
            .collect();
        Ok(Self {
            name: cap.name.clone(),
            t_s: t,
            resistance,
            storage_ml,
            first_drop_s,
            v_sat_ml,
            start_bar: p[0],
            start_rpm: first.rpm,
            target_pressure_bar: cap.target_pressure_bar,
        })
    }

    pub fn resistance_at(&self, tau_s: f64) -> f64 {
        interp(&self.t_s, &self.resistance, tau_s)
    }

    pub fn storage_at(&self, tau_s: f64) -> f64 {
        interp(&self.t_s, &self.storage_ml, tau_s)
    }
}

/// Galette indexée par le volume entré (Digmesa net moins compliance ×
/// variation de pression) depuis le début du remplissage : la résistance et
/// le poids sont ceux que la capture montre au même volume, quel que soit le
/// débit du profil.
pub struct VolumePuck {
    pub name: String,
    u_ml: Vec<f64>,
    resistance: Vec<f64>,
    weight_g: Vec<f64>,
    pub start_bar: f64,
}

impl VolumePuck {
    pub fn from_capture(cap: &Capture, pump: &Pump, scale_delay_s: f64) -> Result<Self, String> {
        let begin = cap
            .samples
            .iter()
            .position(|s| s.mode == "filling")
            .ok_or_else(|| format!("{} : pas de remplissage", cap.name))?;
        let end = cap
            .samples
            .iter()
            .rposition(|s| s.mode == "infusion")
            .ok_or_else(|| format!("{} : pas d'infusion", cap.name))?;
        let samples = &cap.samples[begin..=end];
        let first = &samples[0];
        let t: Vec<f64> = samples.iter().map(|s| s.t_s - first.t_s).collect();
        let p: Vec<f64> = samples.iter().map(|s| s.pressure_bar).collect();
        let w: Vec<f64> = samples
            .iter()
            .map(|s| s.weight_g - first.weight_g)
            .collect();
        let c = pump.compliance_ml_per_bar;
        let p0 = p[0];
        let u: Vec<f64> = samples
            .iter()
            .zip(&p)
            .map(|(s, p)| s.volume_ml - first.volume_ml - c * (p - p0))
            .collect();
        let mut table = (Vec::new(), Vec::new(), Vec::new());
        let mut weight_max: f64 = 0.0;
        for i in 0..t.len() {
            // Le poids vrai à t est celui que la balance affiche au retard près.
            weight_max = weight_max.max(interp(&t, &w, t[i] + scale_delay_s));
            if table.0.last().is_some_and(|&last| u[i] <= last + 1e-6) {
                continue;
            }
            table.0.push(u[i]);
            table.1.push(clamp(
                p[i] / window_slope(&t, &u, t[i], 0.75).max(GEAR_PUMP_MIN_FLOW),
                VOLUME_RESISTANCE_RANGE.0,
                VOLUME_RESISTANCE_RANGE.1,
            ));
            table.2.push(weight_max);
        }
        if table.0.len() < 2 {
            return Err(format!("{} : volume entré inexploitable", cap.name));
        }
        Ok(Self {
            name: cap.name.clone(),
            u_ml: table.0,
            resistance: table.1,
            weight_g: table.2,
            start_bar: p[0],
        })
    }

    /// Galette de résistance constante, qui n'égoutte qu'après `saturation_ml`
    /// entrés : pour les essais sans capture.
    pub fn uniform(resistance: f64, saturation_ml: f64, start_bar: f64) -> Self {
        Self {
            name: "uniforme".to_string(),
            u_ml: vec![0.0, saturation_ml, saturation_ml + 100.0],
            resistance: vec![resistance; 3],
            weight_g: vec![0.0, 0.0, 100.0],
            start_bar,
        }
    }

    pub fn resistance_at(&self, u_ml: f64) -> f64 {
        interp(&self.u_ml, &self.resistance, u_ml)
    }

    /// Poids vrai sorti pour `u_ml` entrés ; au-delà de la capture, tout ce
    /// qui entre sort (1 g par ml).
    pub fn weight_at(&self, u_ml: f64) -> f64 {
        let last = self.u_ml.len() - 1;
        if u_ml > self.u_ml[last] {
            return self.weight_g[last] + (u_ml - self.u_ml[last]);
        }
        interp(&self.u_ml, &self.weight_g, u_ml)
    }
}
