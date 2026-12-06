//! Modèle de la pompe à engrenage et du circuit hydraulique, porté de
//! l'ancien simulateur Python (pompe MPB015) : retard de commande, moteur du
//! premier ordre, vitesse perdue par bar rendue par les capteurs, fuite
//! interne et compliance du circuit.

use std::collections::VecDeque;

/// Pas de la simulation, s.
pub const STEP_S: f64 = 0.005;
/// Mesure de pression et état des capteurs : toutes les 100 ms.
pub const STATUS_PERIOD_STEPS: usize = 20;
/// Pas du moteur : 50 ms.
pub const TICK_PERIOD_STEPS: usize = 10;
/// Horloge de l'écran : jamais 0 (0 vaut « pas de goutte » dans l'ancien
/// régulateur).
pub const CLOCK_OFFSET_MS: u64 = 100_000;

#[derive(Debug, Clone, Copy)]
pub struct Pump {
    pub delay_s: f64,
    pub motor_tau_s: f64,
    pub compliance_ml_per_bar: f64,
    pub rpm_per_pct: f64,
    pub rpm_drop_per_bar: f64,
    pub ml_per_rev: f64,
    /// Fuite interne en points (bar, ml/s), interpolée depuis l'origine.
    pub slip_table: &'static [(f64, f64)],
    /// Vitesse rajoutée par bar par les capteurs, sur une pression en retard.
    pub compensation_rpm_per_bar: f64,
    pub compensation_delay_s: f64,
}

/// MPB015 : 25 tr/min par %, 0,36 ml/tour, 80 tr/min perdus par bar que les
/// capteurs rajoutent d'après la pression lue 100 ms plus tôt ; fuite
/// interpolée sur le banc du 1/12. Retard et compliance sont ceux mesurés
/// avec la MPB003.
pub const MPB015: Pump = Pump {
    delay_s: 0.25,
    motor_tau_s: 0.05,
    compliance_ml_per_bar: 0.45,
    rpm_per_pct: 25.0,
    rpm_drop_per_bar: 80.0,
    ml_per_rev: 0.36,
    slip_table: &[
        (1.93, 1.75),
        (4.95, 3.46),
        (8.3, 5.35),
        (9.13, 5.3),
        (12.0, 5.6),
    ],
    compensation_rpm_per_bar: 80.0,
    compensation_delay_s: 0.1,
};

impl Pump {
    pub fn slip_ml_s(&self, pressure_bar: f64) -> f64 {
        let mut previous = (0.0, 0.0);
        let mut last_two = (previous, previous);
        for &point in self.slip_table {
            if pressure_bar <= point.0 {
                return previous.1
                    + (point.1 - previous.1) * (pressure_bar - previous.0)
                        / (point.0 - previous.0);
            }
            last_two = (previous, point);
            previous = point;
        }
        let ((p0, q0), (p1, q1)) = last_two;
        q1 + (q1 - q0) / (p1 - p0) * (pressure_bar - p1)
    }

    /// Débit net de la pompe : vitesse × cylindrée moins la fuite.
    pub fn net_flow_ml_s(&self, rpm: f64, pressure_bar: f64) -> f64 {
        rpm / 60.0 * self.ml_per_rev - self.slip_ml_s(pressure_bar)
    }
}

/// État de la pompe et du circuit.
pub struct Plant {
    pub pump: Pump,
    pub pressure_bar: f64,
    pub rpm: f64,
    pending: VecDeque<f64>,
    seen_bar: VecDeque<f64>,
}

impl Plant {
    /// `command_pct` : commande en vol au départ (même valeur dans tout le
    /// retard).
    pub fn new(pump: Pump, pressure_bar: f64, rpm: f64, command_pct: f64) -> Self {
        let delay_steps = ((pump.delay_s / STEP_S).round() as usize).max(1);
        let comp_steps = ((pump.compensation_delay_s / STEP_S).round() as usize).max(1);
        Self {
            pump,
            pressure_bar,
            rpm,
            pending: VecDeque::from(vec![command_pct; delay_steps]),
            seen_bar: VecDeque::from(vec![pressure_bar; comp_steps]),
        }
    }

    /// Applique la commande de ce pas (après le retard) et rend le débit net
    /// de la pompe, avant la galette.
    pub fn drive(&mut self, command_pct: f64) -> f64 {
        self.pending.push_back(command_pct);
        let applied = self.pending.pop_front().unwrap_or(command_pct);
        self.seen_bar.push_back(self.pressure_bar);
        let seen = self.seen_bar.pop_front().unwrap_or(self.pressure_bar);
        let pump = &self.pump;
        let setpoint = (pump.rpm_per_pct * applied - pump.rpm_drop_per_bar * self.pressure_bar
            + pump.compensation_rpm_per_bar * seen)
            .max(0.0);
        self.rpm += (setpoint - self.rpm) * STEP_S / pump.motor_tau_s;
        pump.net_flow_ml_s(self.rpm, self.pressure_bar)
    }

    /// Avance la pression d'après le débit net entrant et le débit sortant
    /// par la galette.
    pub fn settle(&mut self, net_ml_s: f64, puck_flow_ml_s: f64) {
        self.pressure_bar = (self.pressure_bar
            + (net_ml_s - puck_flow_ml_s) / self.pump.compliance_ml_per_bar * STEP_S)
            .max(0.0);
    }
}

/// Générateur pseudo-aléatoire (xorshift), pour le bruit de pression : le
/// même germe rend la même infusion.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn next_f64(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Loi normale centrée, écart-type `sigma` (Box-Muller).
    pub fn gauss(&mut self, sigma: f64) -> f64 {
        if sigma == 0.0 {
            return 0.0;
        }
        let u1 = self.next_f64().max(1e-12);
        let u2 = self.next_f64();
        sigma * (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}
