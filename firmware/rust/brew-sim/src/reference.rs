//! Chiffres de référence du simulateur Python `simulate_flow_control.py`
//! (retiré), relevés avec la pompe MPB015, un retard de commande de 0,25 s,
//! sans bruit de pression, une pré-infusion à 25 %, un plafond de 60 % et
//! le PI de la 0.5.21 (Kp 6, Ki 4,5, Kd 0,75). Le simulateur n'importait
//! plus ses constantes depuis la 0.5.21 et ne rejouait pas la compensation
//! de vitesse de la MPB015 : ces deux points ont été réparés pour le relevé.

/// Une infusion de référence.
pub struct Reference {
    pub capture: &'static str,
    /// Débit visé en g/s ; 0 : PI de pression seul.
    pub target_g_s: f64,
    pub peak_bar: f64,
    pub plateau_low_bar: f64,
    pub plateau_mean_bar: f64,
    pub plateau_high_bar: f64,
    /// Premier passage à 8 bar.
    pub reach_s: f64,
    pub stop_s: f64,
}

pub const REFERENCES: &[Reference] = &[
    Reference { capture: "261115-214106", target_g_s: 0.0, peak_bar: 9.8185, plateau_low_bar: 8.8418, plateau_mean_bar: 9.0334, plateau_high_bar: 9.7558, reach_s: 5.30, stop_s: 21.95 },
    Reference { capture: "261116-112941", target_g_s: 0.0, peak_bar: 9.6356, plateau_low_bar: 8.6489, plateau_mean_bar: 8.9258, plateau_high_bar: 9.4891, reach_s: 5.80, stop_s: 15.65 },
    Reference { capture: "261116-150255", target_g_s: 0.0, peak_bar: 9.6517, plateau_low_bar: 8.7992, plateau_mean_bar: 9.0514, plateau_high_bar: 9.6517, reach_s: 3.40, stop_s: 17.65 },
    Reference { capture: "261117-080814", target_g_s: 0.0, peak_bar: 9.4904, plateau_low_bar: 8.7076, plateau_mean_bar: 9.1424, plateau_high_bar: 9.4904, reach_s: 4.90, stop_s: 11.75 },
    Reference { capture: "261117-143024", target_g_s: 0.0, peak_bar: 9.5721, plateau_low_bar: 9.0032, plateau_mean_bar: 9.1547, plateau_high_bar: 9.4620, reach_s: 4.90, stop_s: 11.25 },
    Reference { capture: "261118-081647", target_g_s: 0.0, peak_bar: 9.5921, plateau_low_bar: 9.0098, plateau_mean_bar: 9.2436, plateau_high_bar: 9.5921, reach_s: 5.40, stop_s: 10.55 },
    Reference { capture: "261118-144249", target_g_s: 0.0, peak_bar: 9.6672, plateau_low_bar: 8.7620, plateau_mean_bar: 8.9935, plateau_high_bar: 9.3813, reach_s: 3.80, stop_s: 16.05 },
    Reference { capture: "261119-094236", target_g_s: 0.0, peak_bar: 9.5922, plateau_low_bar: 8.7627, plateau_mean_bar: 8.9882, plateau_high_bar: 9.4606, reach_s: 3.30, stop_s: 21.75 },
    Reference { capture: "261119-145421", target_g_s: 0.0, peak_bar: 9.6790, plateau_low_bar: 8.8128, plateau_mean_bar: 8.9969, plateau_high_bar: 9.5120, reach_s: 3.40, stop_s: 20.05 },
    Reference { capture: "261120-074705", target_g_s: 0.0, peak_bar: 9.5462, plateau_low_bar: 8.7525, plateau_mean_bar: 9.0122, plateau_high_bar: 9.2645, reach_s: 3.80, stop_s: 15.05 },
    Reference { capture: "261120-140212", target_g_s: 0.0, peak_bar: 9.3018, plateau_low_bar: 9.0872, plateau_mean_bar: 9.1801, plateau_high_bar: 9.2891, reach_s: 4.80, stop_s: 10.05 },
    Reference { capture: "261120-142711", target_g_s: 0.0, peak_bar: 9.0052, plateau_low_bar: 8.5631, plateau_mean_bar: 8.7571, plateau_high_bar: 9.0052, reach_s: 4.10, stop_s: 9.85 },
    Reference { capture: "261115-214106", target_g_s: 1.2, peak_bar: 9.1882, plateau_low_bar: 8.7417, plateau_mean_bar: 8.9086, plateau_high_bar: 9.1814, reach_s: 5.30, stop_s: 22.25 },
    Reference { capture: "261116-112941", target_g_s: 1.2, peak_bar: 9.0876, plateau_low_bar: 7.0759, plateau_mean_bar: 7.7334, plateau_high_bar: 8.2614, reach_s: 5.80, stop_s: 17.35 },
    Reference { capture: "261116-150255", target_g_s: 1.2, peak_bar: 9.0297, plateau_low_bar: 8.0827, plateau_mean_bar: 8.6644, plateau_high_bar: 8.9783, reach_s: 3.40, stop_s: 18.25 },
    Reference { capture: "261117-080814", target_g_s: 1.2, peak_bar: 8.9084, plateau_low_bar: 6.4649, plateau_mean_bar: 7.0518, plateau_high_bar: 7.9036, reach_s: 4.90, stop_s: 13.25 },
    Reference { capture: "261117-143024", target_g_s: 1.2, peak_bar: 9.2409, plateau_low_bar: 6.4450, plateau_mean_bar: 7.0521, plateau_high_bar: 8.0525, reach_s: 4.90, stop_s: 12.65 },
    Reference { capture: "261118-081647", target_g_s: 1.2, peak_bar: 8.9983, plateau_low_bar: 6.5911, plateau_mean_bar: 7.1071, plateau_high_bar: 8.1784, reach_s: 5.40, stop_s: 11.45 },
    Reference { capture: "261118-144249", target_g_s: 1.2, peak_bar: 9.3517, plateau_low_bar: 7.0864, plateau_mean_bar: 7.6629, plateau_high_bar: 8.7518, reach_s: 3.80, stop_s: 17.95 },
    Reference { capture: "261119-094236", target_g_s: 1.2, peak_bar: 9.4989, plateau_low_bar: 8.2177, plateau_mean_bar: 8.6850, plateau_high_bar: 8.9865, reach_s: 3.30, stop_s: 22.25 },
    Reference { capture: "261119-145421", target_g_s: 1.2, peak_bar: 9.6036, plateau_low_bar: 8.5431, plateau_mean_bar: 8.7797, plateau_high_bar: 9.3321, reach_s: 3.40, stop_s: 20.25 },
    Reference { capture: "261120-074705", target_g_s: 1.2, peak_bar: 9.4660, plateau_low_bar: 7.0787, plateau_mean_bar: 7.4207, plateau_high_bar: 8.6290, reach_s: 3.80, stop_s: 17.15 },
    Reference { capture: "261120-140212", target_g_s: 1.2, peak_bar: 8.6714, plateau_low_bar: 6.1668, plateau_mean_bar: 6.6704, plateau_high_bar: 7.6933, reach_s: 4.80, stop_s: 11.15 },
    Reference { capture: "261120-142711", target_g_s: 1.2, peak_bar: 8.6162, plateau_low_bar: 5.8649, plateau_mean_bar: 6.3599, plateau_high_bar: 7.3462, reach_s: 4.10, stop_s: 11.05 },
];
