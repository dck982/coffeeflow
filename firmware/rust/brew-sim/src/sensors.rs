//! Chaîne de mesure de l'écran : Digmesa (impulsions datées à la ms, débit
//! sur les dernières impulsions), balance retardée et quantifiée, pression
//! échantillonnée. Porté de l'ancien simulateur Python.

pub const PULSES_PER_LITER: f64 = 2490.0;
/// Volume d'une impulsion du Digmesa, ml (≈ 0,4).
pub const ML_PER_PULSE: f64 = 1000.0 / PULSES_PER_LITER;
const FLOW_RUN_GAP_MS: f64 = 1000.0;
const FLOW_HISTORY_CAPACITY: usize = 16;
/// Impulsions de la fenêtre du débit de commande (`CONTROL_FLOW_PULSES`).
pub const CONTROL_PULSES: i64 = 3;

/// Compteur d'impulsions de la carte capteurs : front daté à la ms (u16).
pub struct DigmesaSensor {
    pulses_f: f64,
    pub count: i64,
    pub last_edge_ms: u16,
}

impl DigmesaSensor {
    /// `phase` : fraction d'impulsion déjà comptée au départ, dans [0, 1).
    pub fn new(phase: f64) -> Self {
        let pulses_f = 1000.0 + phase;
        Self {
            pulses_f,
            count: pulses_f as i64,
            last_edge_ms: 0,
        }
    }

    pub fn advance(&mut self, volume_step_ml: f64, t_prev_s: f64, dt_s: f64) {
        let before = self.pulses_f;
        self.pulses_f += volume_step_ml / ML_PER_PULSE;
        for k in (before as i64 + 1)..=(self.pulses_f as i64) {
            let edge_s = t_prev_s + dt_s * (k as f64 - before) / (self.pulses_f - before);
            self.last_edge_ms = ((edge_s * 1000.0).round() as i64 & 0xFFFF) as u16;
        }
        self.count = self.pulses_f as i64;
    }
}

/// `on_status_flow` et `control_flow_ml_s` du cœur de l'écran.
pub struct ScreenFlow {
    pulses: i64,
    history: Vec<(i64, u16)>,
    last_edge_received_s: Option<f64>,
    pulse_count: i64,
}

impl ScreenFlow {
    pub fn new(pulses: i64) -> Self {
        Self {
            pulses,
            history: Vec::new(),
            last_edge_received_s: None,
            pulse_count: 0,
        }
    }

    /// Compteur déjà lu avant le départ (sans historique de fronts).
    pub fn with_count(mut self, count: i64) -> Self {
        self.pulse_count = count;
        self
    }

    pub fn on_status(&mut self, now_s: f64, count: i64, edge_ms: u16) {
        let changed = self
            .history
            .last()
            .is_none_or(|last| count != self.pulse_count || edge_ms != last.1);
        if !self.history.is_empty() && count < self.pulse_count {
            self.history.clear();
        }
        if changed
            && let Some(received) = self.last_edge_received_s
            && (now_s - received) * 1000.0 > FLOW_RUN_GAP_MS
        {
            self.history.clear();
        }
        self.pulse_count = count;
        if changed {
            if self.history.len() == FLOW_HISTORY_CAPACITY {
                self.history.remove(0);
            }
            self.history.push((count, edge_ms));
            self.last_edge_received_s = Some(now_s);
        }
    }

    pub fn volume_ml(&self) -> f64 {
        self.pulse_count as f64 * ML_PER_PULSE
    }

    /// Débit sur les dernières impulsions, borné par le temps depuis le
    /// dernier front reçu.
    pub fn control_flow_ml_s(&self, now_s: f64) -> Option<f64> {
        let latest = *self.history.last()?;
        let anchor = self
            .history
            .iter()
            .rev()
            .find(|s| latest.0 - s.0 >= self.pulses)?;
        let delta_ms = latest.1.wrapping_sub(anchor.1);
        if delta_ms == 0 {
            return None;
        }
        let rate = (latest.0 - anchor.0) as f64 * ML_PER_PULSE * 1000.0 / delta_ms as f64;
        let since_edge_s = now_s - self.last_edge_received_s?;
        Some(if since_edge_s > 0.0 {
            rate.min(ML_PER_PULSE / since_edge_s)
        } else {
            rate
        })
    }
}

/// Balance : poids vrai retardé, jamais décroissant, au dixième de gramme.
#[derive(Default)]
pub struct Scale {
    true_g: f64,
    pub shown_g: f64,
}

impl Scale {
    /// Mesure du pas : `delayed_true_g` est le poids vrai d'il y a le retard
    /// de la balance.
    pub fn sample(&mut self, delayed_true_g: f64) {
        self.true_g = self.true_g.max(delayed_true_g);
        self.shown_g = (self.true_g * 10.0).round() / 10.0;
    }
}
