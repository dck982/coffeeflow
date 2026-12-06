//! Infusion simulée avec le moteur de phases : le crate `brew` commande la
//! pompe, le modèle de pompe et de galette rend les mesures.

use brew::{Engine, EngineParams, EngineStop, Inputs, Profile};

use crate::capture::VolumePuck;
use crate::metrics::{Row, Trace};
use crate::model::{
    CLOCK_OFFSET_MS, Plant, Pump, Rng, STATUS_PERIOD_STEPS, STEP_S, TICK_PERIOD_STEPS,
};
use crate::sensors::{CONTROL_PULSES, DigmesaSensor, Scale, ScreenFlow};

#[derive(Debug, Clone, Copy)]
pub struct Options {
    pub scale_delay_s: f64,
    pub noise_bar: f64,
    pub seed: u64,
    pub max_s: f64,
    /// Temps simulé après l'arrêt de la pompe, pour le poids final.
    pub tail_s: f64,
    pub digmesa_phase: f64,
    pub params: EngineParams,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            scale_delay_s: 0.3,
            noise_bar: 0.02,
            seed: 0,
            max_s: 90.0,
            tail_s: 8.0,
            digmesa_phase: 0.5,
            params: EngineParams::default(),
        }
    }
}

/// Une phase traversée, sur l'horloge de l'infusion.
#[derive(Debug, Clone)]
pub struct Span {
    pub index: usize,
    pub start_s: f64,
    pub end_s: f64,
}

pub struct Run {
    pub trace: Trace,
    pub spans: Vec<Span>,
    /// Instant où le moteur a fini ; `None` s'il n'a pas fini avant `max_s`.
    pub stop_s: Option<f64>,
    pub stop: Option<EngineStop>,
    /// Poids affiché à l'arrêt, g.
    pub weight_at_stop_g: f64,
    /// Poids affiché à la fin du temps simulé après l'arrêt, g.
    pub final_weight_g: f64,
}

/// Commande entière en %, comme l'écran l'envoie.
fn command_pct(pump_pct: f32) -> f64 {
    (pump_pct.round() as f64).clamp(0.0, 100.0)
}

pub fn simulate(profile: &Profile, puck: &VolumePuck, pump: Pump, opts: &Options) -> Run {
    let mut rng = Rng::new(opts.seed);
    let mut engine = Engine::new(profile, opts.params, CLOCK_OFFSET_MS);
    let mut sensor = DigmesaSensor::new(opts.digmesa_phase);
    let mut screen = ScreenFlow::new(CONTROL_PULSES).with_count(sensor.count);
    let mut scale = Scale::default();
    let mut plant = Plant::new(pump, puck.start_bar, 0.0, 0.0);
    let scale_steps = (opts.scale_delay_s / STEP_S).round() as usize;
    let mut inflow_ml = 0.0;
    let mut inflow_history: Vec<f64> = Vec::new();
    let (mut screen_pressure, mut pressure_ms) = (plant.pressure_bar, CLOCK_OFFSET_MS);
    let mut command = 0.0;
    let mut net = 0.0;
    let mut flow_status: Option<f64> = None;
    let mut setpoint = f64::NAN;
    let mut cup_flow = f64::NAN;
    let mut regulation = "off";
    let mut phase = 0;
    let mut spans: Vec<Span> = Vec::new();
    let mut trace = Trace::new();
    let mut stop_s = None;
    let mut stop = None;
    let mut weight_at_stop_g = 0.0;
    let steps = (opts.max_s / STEP_S) as usize;
    for i in 0..steps {
        let t = i as f64 * STEP_S;
        let now_ms = CLOCK_OFFSET_MS + (t * 1000.0).round() as u64;
        if let Some(stopped) = stop_s
            && t >= stopped + opts.tail_s
        {
            break;
        }
        if i % STATUS_PERIOD_STEPS == 0 {
            screen_pressure = plant.pressure_bar + rng.gauss(opts.noise_bar);
            pressure_ms = now_ms;
        }
        if i % STATUS_PERIOD_STEPS == STATUS_PERIOD_STEPS / 2 {
            screen.on_status(t, sensor.count, sensor.last_edge_ms);
        }
        if i % STATUS_PERIOD_STEPS == 6 {
            let delayed_ml = if i >= scale_steps {
                inflow_history[i - scale_steps]
            } else {
                0.0
            };
            scale.sample(puck.weight_at(delayed_ml));
        }
        if i % TICK_PERIOD_STEPS == 0 && stop_s.is_none() {
            let flow = screen.control_flow_ml_s(t);
            flow_status = flow;
            let inputs = Inputs {
                pressure_bar: Some(screen_pressure as f32),
                pressure_sample_ms: pressure_ms,
                pump_flow_ml_s: flow.unwrap_or(0.0) as f32,
                pumped_ml: screen.volume_ml() as f32,
                weight_g: Some(scale.shown_g as f32),
            };
            let out = engine.tick(now_ms, &inputs);
            if out.phase_changed {
                if let Some(last) = spans.last_mut() {
                    last.end_s = t;
                }
                spans.push(Span {
                    index: out.phase_index,
                    start_s: t,
                    end_s: t,
                });
            }
            phase = out.phase_index;
            regulation = out.regulation.text();
            setpoint = out.pressure_setpoint_bar.map_or(f64::NAN, f64::from);
            cup_flow = out.cup_flow_g_s.map_or(f64::NAN, f64::from);
            command = command_pct(out.pump_pct);
            if let Some(reason) = out.done {
                stop_s = Some(t);
                stop = Some(reason);
                weight_at_stop_g = scale.shown_g;
                if let Some(last) = spans.last_mut() {
                    last.end_s = t;
                }
            }
        }
        if i % STATUS_PERIOD_STEPS == 0 {
            trace.push(Row {
                t_s: t,
                pressure_bar: plant.pressure_bar,
                weight_g: scale.shown_g,
                pump_pct: command,
                setpoint_bar: setpoint,
                flow_ml_s: flow_status.unwrap_or(f64::NAN),
                net_flow_ml_s: net,
                cup_flow_g_s: cup_flow,
                phase,
                regulation,
            });
        }
        net = plant.drive(command);
        let puck_flow = plant.pressure_bar / puck.resistance_at(inflow_ml);
        plant.settle(net, puck_flow);
        inflow_ml += puck_flow * STEP_S;
        inflow_history.push(inflow_ml);
        sensor.advance(net.max(0.0) * STEP_S, t, STEP_S);
    }
    if stop_s.is_none() {
        weight_at_stop_g = scale.shown_g;
        if let Some(last) = spans.last_mut() {
            last.end_s = trace.last().map_or(0.0, |r| r.t_s);
        }
    }
    Run {
        trace,
        spans,
        stop_s,
        stop,
        weight_at_stop_g,
        final_weight_g: scale.shown_g,
    }
}
