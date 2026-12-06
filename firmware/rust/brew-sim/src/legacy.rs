//! Régulateur d'infusion d'avant le moteur de phases (`Machine::tick` de
//! screen-core, jusqu'à la 0.5.21) tel que l'ancien simulateur Python le
//! reproduisait : rampe en pourcentage, PI de pression avec terme dérivé à la
//! montée, cascade de débit en tasse. Il ne sert qu'au calage du modèle
//! contre les simulateurs Python ; le moteur de phases le remplace.

use crate::capture::{FIRST_DROP_G, TimePuck, clamp};
use crate::metrics::{Row, Trace};
use crate::model::{
    CLOCK_OFFSET_MS, Plant, Pump, Rng, STATUS_PERIOD_STEPS, STEP_S, TICK_PERIOD_STEPS,
};
use crate::sensors::{CONTROL_PULSES, DigmesaSensor, ScreenFlow};

const KP_PCT_PER_BAR: f64 = 6.0;
const KI_PCT_PER_BAR_SECOND: f64 = 4.5;
const KD_PCT_PER_BAR_PER_S: f64 = 0.75;
const MINIMUM_BREW_PUMP_PCT: i64 = 15;
const ACTIVATION_FRACTION: f64 = 2.0 / 3.0;
const MAX_INTEGRATION_MS: u64 = 400;
const SLOPE_MAX_SPAN_MS: u64 = 400;
const BREW_RAMP_STEP_PCT: i64 = 5;
const BREW_RAMP_DURATION_MS: u64 = 2500;

const COMPLIANCE_ML_PER_BAR: f64 = 0.45;
const FLOW_TIME_CONSTANT_S: f64 = 2.0;
const FLOW_RATE_TIME_CONSTANT_S: f64 = 6.0;
const FLOW_MAX_RATE_BAR_S: f64 = 2.0;
const FLOW_ACTIVATION_FRACTION: f64 = 0.9;
const FLOW_MIN_PRESSURE_FRACTION: f64 = 2.0 / 3.0;
const MIN_MEASURED_G_S: f64 = 0.3;
const CUP_FLOW_WINDOW_MS: u64 = 1500;
const CUP_FLOW_MIN_WINDOW_MS: u64 = 1000;
const CUP_FLOW_ANCHOR_PERIOD_MS: u64 = 250;
const CUP_FLOW_ANCHORS: usize = (CUP_FLOW_WINDOW_MS / CUP_FLOW_ANCHOR_PERIOD_MS) as usize;

#[derive(Debug, Clone, Copy)]
pub struct Config {
    pub target_pressure_bar: f64,
    /// 0 : régulation de débit désactivée, PI de pression seul.
    pub target_flow_g_s: f64,
    pub brew_pump_pct: i64,
    pub preinfusion_pump_pct: i64,
    pub target_weight_g: f64,
    pub stop_lead_g: f64,
}

impl Default for Config {
    /// Plafond de 60 % et pré-infusion à 25 % : les réglages de la MPB015.
    fn default() -> Self {
        Self {
            target_pressure_bar: 9.0,
            target_flow_g_s: 0.0,
            brew_pump_pct: 60,
            preinfusion_pump_pct: 25,
            target_weight_g: 20.0,
            stop_lead_g: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Input {
    pub weight_g: f64,
    pub pressure_bar: f64,
    pub pressure_valid: bool,
    pub pressure_sample_ms: u64,
    pub flow_ml_s: f64,
    pub flow_valid: bool,
    pub volume_ml: f64,
}

pub struct Machine {
    config: Config,
    starting_weight_g: f64,
    finished: bool,
    phase_started_ms: u64,
    ramp_start_pct: i64,
    pub pump_pct: i64,
    ramp_active: bool,
    ramp_step_period_ms: u64,
    control_active: bool,
    integral_pct: f64,
    last_control_ms: u64,
    history: Vec<(u64, f64)>,
    derivative_active: bool,
    last_sample_ms: u64,
    pub setpoint_bar: f64,
    setpoint_rate_bar_s: f64,
    pub first_drop_ms: u64,
    flow_control_started: bool,
    slope_bar_s: f64,
    last_flow_control_ms: u64,
    flow_anchors: Vec<(u64, f64, f64, f64)>,
}

impl Machine {
    pub fn new(config: Config, now_ms: u64) -> Self {
        let target_pct = config.brew_pump_pct.max(MINIMUM_BREW_PUMP_PCT);
        let ramp_start_pct = config
            .preinfusion_pump_pct
            .clamp(MINIMUM_BREW_PUMP_PCT, target_pct);
        let ramp_active = ramp_start_pct < target_pct;
        let ramp_step_period_ms = if ramp_active {
            let steps = (target_pct - ramp_start_pct + BREW_RAMP_STEP_PCT - 1) / BREW_RAMP_STEP_PCT;
            BREW_RAMP_DURATION_MS / steps as u64
        } else {
            0
        };
        Self {
            config,
            starting_weight_g: 0.0,
            finished: false,
            phase_started_ms: now_ms,
            ramp_start_pct,
            pump_pct: ramp_start_pct,
            ramp_active,
            ramp_step_period_ms,
            control_active: false,
            integral_pct: ramp_start_pct as f64,
            last_control_ms: now_ms,
            history: Vec::new(),
            derivative_active: true,
            last_sample_ms: 0,
            setpoint_bar: config.target_pressure_bar,
            setpoint_rate_bar_s: 0.0,
            first_drop_ms: 0,
            flow_control_started: false,
            slope_bar_s: 0.0,
            last_flow_control_ms: now_ms,
            flow_anchors: Vec::new(),
        }
    }

    fn target_pump_pct(&self) -> i64 {
        self.config.brew_pump_pct.max(MINIMUM_BREW_PUMP_PCT)
    }

    fn floor_bar(&self) -> f64 {
        self.config.target_pressure_bar * FLOW_MIN_PRESSURE_FRACTION
    }

    fn record_cup_flow_anchor(&mut self, now_ms: u64, inp: &Input) {
        let due = self
            .flow_anchors
            .last()
            .is_none_or(|a| now_ms - a.0 >= CUP_FLOW_ANCHOR_PERIOD_MS);
        if !due || !inp.pressure_valid {
            return;
        }
        if self.flow_anchors.len() == CUP_FLOW_ANCHORS {
            self.flow_anchors.remove(0);
        }
        self.flow_anchors
            .push((now_ms, inp.weight_g, inp.volume_ml, inp.pressure_bar));
    }

    /// Filtre complémentaire : débit de la balance sur la fenêtre plus
    /// l'écart entre le Digmesa courant et sa moyenne, compliance retirée.
    fn cup_flow_g_s(&self, now_ms: u64, inp: &Input) -> Option<f64> {
        let &(t0, w0, v0, p0) = self.flow_anchors.first()?;
        let span_ms = now_ms - t0;
        if span_ms < CUP_FLOW_MIN_WINDOW_MS {
            return None;
        }
        let span_s = span_ms as f64 / 1000.0;
        let c = COMPLIANCE_ML_PER_BAR;
        let scale = (inp.weight_g - w0) / span_s;
        let mean = (inp.volume_ml - v0 - c * (inp.pressure_bar - p0)) / span_s;
        let now = inp.flow_ml_s - c * self.slope_bar_s;
        Some((scale + now - mean).max(0.0))
    }

    fn update_flow_control(&mut self, now_ms: u64, inp: &Input) {
        let floor_bar = self.floor_bar();
        let ceiling_bar = self.config.target_pressure_bar;
        let dt_s = (now_ms - self.last_flow_control_ms) as f64 / 1000.0;
        self.last_flow_control_ms = now_ms;
        if !inp.flow_valid || !inp.pressure_valid {
            return;
        }
        let Some(cup_g_s) = self.cup_flow_g_s(now_ms, inp) else {
            return;
        };
        let wanted_bar = if cup_g_s < MIN_MEASURED_G_S {
            ceiling_bar
        } else {
            clamp(
                inp.pressure_bar / cup_g_s * self.config.target_flow_g_s,
                floor_bar,
                ceiling_bar,
            )
        };
        let error_bar = wanted_bar - self.setpoint_bar;
        // Filtre du second ordre : la pente suit celle de la pression voulue.
        self.setpoint_rate_bar_s = clamp(
            self.setpoint_rate_bar_s
                + error_bar * dt_s / (FLOW_TIME_CONSTANT_S * FLOW_RATE_TIME_CONSTANT_S),
            -FLOW_MAX_RATE_BAR_S,
            FLOW_MAX_RATE_BAR_S,
        );
        let step =
            error_bar * (dt_s / FLOW_TIME_CONSTANT_S).min(1.0) + self.setpoint_rate_bar_s * dt_s;
        self.setpoint_bar = clamp(self.setpoint_bar + step, floor_bar, ceiling_bar);
        let at_bound = (self.setpoint_bar <= floor_bar && self.setpoint_rate_bar_s < 0.0)
            || (self.setpoint_bar >= ceiling_bar && self.setpoint_rate_bar_s > 0.0);
        if at_bound {
            self.setpoint_rate_bar_s = 0.0;
        }
    }

    fn record_pressure(&mut self, sample_ms: u64, pressure_bar: f64) -> Option<f64> {
        let mut slope = None;
        if self.history.len() == 2 {
            let (oldest_ms, oldest_bar) = self.history[0];
            let span_ms = sample_ms.saturating_sub(oldest_ms);
            if span_ms > 0 && span_ms <= SLOPE_MAX_SPAN_MS {
                slope = Some((pressure_bar - oldest_bar) / (span_ms as f64 / 1000.0));
            }
        }
        self.history.push((sample_ms, pressure_bar));
        if self.history.len() > 2 {
            self.history.remove(0);
        }
        slope
    }

    /// Commande de pompe en %, ou `None` une fois le poids d'arrêt atteint.
    pub fn tick(&mut self, now_ms: u64, inp: &Input) -> Option<i64> {
        if self.finished {
            return None;
        }
        let stop_weight_g = self.config.target_weight_g - self.config.stop_lead_g;
        if inp.weight_g - self.starting_weight_g >= stop_weight_g {
            self.finished = true;
            return None;
        }
        let new_sample = inp.pressure_valid && inp.pressure_sample_ms != self.last_sample_ms;
        let mut slope_now = None;
        if new_sample {
            self.last_sample_ms = inp.pressure_sample_ms;
            slope_now = self.record_pressure(inp.pressure_sample_ms, inp.pressure_bar);
            if let Some(slope) = slope_now {
                self.slope_bar_s = slope;
            }
        }
        if self.config.target_flow_g_s > 0.0 {
            self.record_cup_flow_anchor(now_ms, inp);
            if self.first_drop_ms == 0 && inp.weight_g - self.starting_weight_g >= FIRST_DROP_G {
                self.first_drop_ms = now_ms;
            }
            if !self.flow_control_started
                && self.first_drop_ms != 0
                && inp.pressure_valid
                && inp.pressure_bar >= self.config.target_pressure_bar * FLOW_ACTIVATION_FRACTION
            {
                self.flow_control_started = true;
                self.last_flow_control_ms = now_ms;
            }
            if self.flow_control_started {
                self.update_flow_control(now_ms, inp);
            }
        }
        if self.ramp_active {
            let target_pct = self.target_pump_pct();
            let steps = (now_ms - self.phase_started_ms) / self.ramp_step_period_ms;
            self.pump_pct =
                (self.ramp_start_pct + steps as i64 * BREW_RAMP_STEP_PCT).min(target_pct);
            let error_bar = self.setpoint_bar - inp.pressure_bar;
            let minimum_bumpless = MINIMUM_BREW_PUMP_PCT as f64 + KP_PCT_PER_BAR * error_bar;
            let ready = inp.pressure_valid
                && inp.pressure_bar >= self.setpoint_bar * ACTIVATION_FRACTION
                && self.pump_pct as f64 >= minimum_bumpless;
            if ready {
                self.ramp_active = false;
            } else if self.pump_pct >= target_pct {
                self.ramp_active = false;
                self.integral_pct = self.pump_pct as f64;
                self.last_control_ms = now_ms;
            }
        }
        if !self.ramp_active && new_sample {
            let elapsed_ms = (now_ms - self.last_control_ms).min(MAX_INTEGRATION_MS);
            self.last_control_ms = now_ms;
            let error_bar = self.setpoint_bar - inp.pressure_bar;
            let floor = MINIMUM_BREW_PUMP_PCT as f64;
            let ceiling = self.target_pump_pct() as f64;
            if self.control_active && slope_now.is_some_and(|s| s <= 0.0) {
                self.derivative_active = false;
            }
            let derivative_pct = if self.derivative_active {
                KD_PCT_PER_BAR_PER_S * slope_now.unwrap_or(0.0)
            } else {
                0.0
            };
            if !self.control_active && inp.pressure_bar >= self.setpoint_bar * ACTIVATION_FRACTION {
                self.control_active = true;
                self.integral_pct = clamp(
                    self.pump_pct as f64 - KP_PCT_PER_BAR * error_bar,
                    floor,
                    ceiling,
                );
            } else if self.control_active {
                let proportional = KP_PCT_PER_BAR * error_bar;
                let candidate = self.integral_pct
                    + KI_PCT_PER_BAR_SECOND * error_bar * (elapsed_ms as f64 / 1000.0);
                let output = proportional + candidate - derivative_pct;
                let winds_up_high = output > ceiling && error_bar > 0.0;
                let winds_up_low = output < floor && error_bar < 0.0;
                if !winds_up_high && !winds_up_low {
                    self.integral_pct = clamp(candidate, floor, ceiling);
                }
            }
            if self.control_active {
                let output = clamp(
                    KP_PCT_PER_BAR * error_bar + self.integral_pct - derivative_pct,
                    floor,
                    ceiling,
                );
                self.pump_pct = output.round() as i64;
            }
        }
        Some(self.pump_pct)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Options {
    pub scale_delay_s: f64,
    pub noise_bar: f64,
    pub seed: u64,
    pub max_s: f64,
    /// Fraction d'impulsion déjà comptée au départ du Digmesa.
    pub digmesa_phase: f64,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            scale_delay_s: 0.3,
            noise_bar: 0.02,
            seed: 0,
            max_s: 60.0,
            digmesa_phase: 0.5,
        }
    }
}

pub struct Shot {
    pub trace: Trace,
    pub first_drop_s: Option<f64>,
    pub stop_s: f64,
}

/// Rejoue une infusion de la capture avec l'ancien régulateur : la galette
/// suit le temps de la capture (calée sur la première goutte simulée).
pub fn simulate_shot(puck: &TimePuck, pump: Pump, config: Config, opts: &Options) -> Shot {
    let mut rng = Rng::new(opts.seed);
    let mut machine = Machine::new(config, CLOCK_OFFSET_MS);
    let mut sensor = DigmesaSensor::new(opts.digmesa_phase);
    let mut screen = ScreenFlow::new(CONTROL_PULSES);
    let mut plant = Plant::new(
        pump,
        puck.start_bar,
        puck.start_rpm,
        machine.pump_pct as f64,
    );
    let scale_steps = (opts.scale_delay_s / STEP_S).round() as usize;
    let mut outflow = 0.0;
    let mut outflow_history: Vec<f64> = Vec::new();
    let (mut screen_pressure, mut pressure_ms) = (plant.pressure_bar, CLOCK_OFFSET_MS);
    let (mut screen_weight, mut true_w) = (0.0_f64, 0.0_f64);
    let mut trace = Trace::new();
    let mut drop_step: Option<usize> = None;
    let mut first_drop_s = None;
    let mut flow_status = None;
    let mut stop_s = None;
    let mut net = 0.0;
    let steps = (opts.max_s / STEP_S) as usize;
    for i in 0..steps {
        let t = i as f64 * STEP_S;
        let now_ms = CLOCK_OFFSET_MS + (t * 1000.0).round() as u64;
        if i % STATUS_PERIOD_STEPS == 0 {
            screen_pressure = plant.pressure_bar + rng.gauss(opts.noise_bar);
            pressure_ms = now_ms;
        }
        if i % STATUS_PERIOD_STEPS == STATUS_PERIOD_STEPS / 2 {
            screen.on_status(t, sensor.count, sensor.last_edge_ms);
        }
        if i % STATUS_PERIOD_STEPS == 6 {
            let out = if i >= scale_steps {
                outflow_history[i - scale_steps]
            } else {
                0.0
            };
            let mut stored = puck.v_sat_ml;
            if let Some(d) = drop_step {
                let tau_out = puck.first_drop_s - opts.scale_delay_s + (t - d as f64 * STEP_S);
                stored += puck.storage_at(tau_out)
                    - puck.storage_at(puck.first_drop_s - opts.scale_delay_s);
            }
            true_w = true_w.max(out - stored);
            screen_weight = (true_w * 10.0).round() / 10.0;
        }
        if i % TICK_PERIOD_STEPS == 0 {
            let flow = screen.control_flow_ml_s(t);
            flow_status = flow;
            let inp = Input {
                weight_g: screen_weight,
                pressure_bar: screen_pressure,
                pressure_valid: true,
                pressure_sample_ms: pressure_ms,
                flow_ml_s: flow.unwrap_or(0.0),
                flow_valid: flow.is_some(),
                volume_ml: screen.volume_ml(),
            };
            if machine.tick(now_ms, &inp).is_none() {
                stop_s = Some(t);
                break;
            }
            if machine.first_drop_ms != 0 && first_drop_s.is_none() {
                first_drop_s = Some(t);
            }
        }
        if i % STATUS_PERIOD_STEPS == 0 {
            if drop_step.is_none() && screen_weight >= FIRST_DROP_G {
                drop_step = Some(i);
                if first_drop_s.is_none() {
                    first_drop_s = Some(t);
                }
            }
            trace.push(Row {
                t_s: t,
                pressure_bar: plant.pressure_bar,
                weight_g: screen_weight,
                pump_pct: machine.pump_pct as f64,
                setpoint_bar: machine.setpoint_bar,
                flow_ml_s: flow_status.unwrap_or(f64::NAN),
                net_flow_ml_s: net,
                cup_flow_g_s: f64::NAN,
                phase: 0,
                regulation: "legacy",
            });
        }
        net = plant.drive(machine.pump_pct as f64);
        let tau = match drop_step {
            None => t.min(puck.first_drop_s - opts.scale_delay_s - 0.01),
            Some(d) => puck.first_drop_s + (t - d as f64 * STEP_S),
        };
        let puck_flow = plant.pressure_bar / puck.resistance_at(tau);
        plant.settle(net, puck_flow);
        outflow += puck_flow * STEP_S;
        outflow_history.push(outflow);
        sensor.advance(net.max(0.0) * STEP_S, t, STEP_S);
    }
    let stop_s = stop_s.unwrap_or_else(|| trace.last().map_or(0.0, |r| r.t_s));
    Shot {
        trace,
        first_drop_s,
        stop_s,
    }
}
