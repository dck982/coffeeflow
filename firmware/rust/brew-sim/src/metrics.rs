//! Tracé d'une infusion simulée et métriques du plateau.

/// Une ligne du tracé, tous les 100 ms.
#[derive(Debug, Clone, Copy)]
pub struct Row {
    pub t_s: f64,
    pub pressure_bar: f64,
    pub weight_g: f64,
    pub pump_pct: f64,
    /// Consigne du PI de pression (NaN : aucune).
    pub setpoint_bar: f64,
    /// Débit du Digmesa vu par l'écran (NaN : pas encore calculable).
    pub flow_ml_s: f64,
    /// Débit net réel de la pompe, avant la galette.
    pub net_flow_ml_s: f64,
    /// Débit en tasse estimé (NaN : aucun).
    pub cup_flow_g_s: f64,
    pub phase: usize,
    pub regulation: &'static str,
}

pub type Trace = Vec<Row>;

#[derive(Debug, Clone, Copy)]
pub struct Summary {
    pub peak_bar: f64,
    pub plateau_low_bar: f64,
    pub plateau_mean_bar: f64,
    pub plateau_high_bar: f64,
    pub command_low_pct: f64,
    pub command_high_pct: f64,
    /// Premier passage au seuil du plateau.
    pub reach_s: f64,
}

/// Plateau : de 2 s après le premier passage à `reach_bar` jusqu'à `end_s`.
/// `None` si le seuil n'est jamais atteint ou si le plateau est trop court.
pub fn summarize(trace: &[Row], reach_bar: f64, end_s: f64) -> Option<Summary> {
    let reach_s = trace.iter().find(|r| r.pressure_bar >= reach_bar)?.t_s;
    let plateau: Vec<&Row> = trace
        .iter()
        .filter(|r| r.t_s >= reach_s + 2.0 && r.t_s <= end_s)
        .collect();
    if plateau.len() < 3 {
        return None;
    }
    let low = plateau
        .iter()
        .map(|r| r.pressure_bar)
        .fold(f64::MAX, f64::min);
    let high = plateau
        .iter()
        .map(|r| r.pressure_bar)
        .fold(f64::MIN, f64::max);
    let mean = plateau.iter().map(|r| r.pressure_bar).sum::<f64>() / plateau.len() as f64;
    let peak = trace
        .iter()
        .filter(|r| r.t_s <= end_s)
        .map(|r| r.pressure_bar)
        .fold(f64::MIN, f64::max);
    Some(Summary {
        peak_bar: peak,
        plateau_low_bar: low,
        plateau_mean_bar: mean,
        plateau_high_bar: high,
        command_low_pct: plateau.iter().map(|r| r.pump_pct).fold(f64::MAX, f64::min),
        command_high_pct: plateau.iter().map(|r| r.pump_pct).fold(f64::MIN, f64::max),
        reach_s,
    })
}
