//! Critères du niveau 2 sur une infusion simulée avec le moteur de phases.

use brew::{Control, Kind, Level, OPV_LIMIT_BAR, Phase, Profile};

use crate::engine_run::Run;
use crate::metrics::{Summary, summarize};

/// Remplissage : écart du débit Digmesa à la consigne après 1 s, ml/s.
pub const FILLING_TOLERANCE_ML_S: f64 = 0.3;
/// Dépassement de la limite pendant la rampe, bar.
pub const RAMP_OVERSHOOT_BAR: f64 = 0.3;
/// Pic au-dessus de la consigne d'infusion, bar.
pub const PEAK_OVER_BAR: f64 = 0.55;
/// Plateau : de la consigne moins 0,1 à la consigne plus 0,2 bar.
pub const PLATEAU_BELOW_BAR: f64 = 0.1;
pub const PLATEAU_ABOVE_BAR: f64 = 0.2;
/// Montée à la consigne moins 1 bar, après la fin de la pré-infusion.
pub const RISE_RANGE_S: (f64, f64) = (2.5, 4.0);

#[derive(Debug, Clone)]
pub struct PhaseLine {
    pub name: String,
    pub kind: Kind,
    pub start_s: f64,
    pub duration_s: f64,
    /// La phase a fini à son délai, non à une condition.
    pub timed_out: bool,
    pub end_pressure_bar: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Check {
    pub value: f64,
    pub ok: bool,
}

#[derive(Debug, Clone)]
pub struct Report {
    pub phases: Vec<PhaseLine>,
    /// Consigne de pression de l'infusion (phase `brew` en pression).
    pub brew_bar: Option<f64>,
    pub summary: Option<Summary>,
    pub peak_bar: f64,
    /// Remplissage : plus grand écart du débit mesuré, ml/s.
    pub filling_hold: Option<Check>,
    pub filling_mean_ml_s: Option<f64>,
    /// Plus grand dépassement de la limite pendant une rampe, bar.
    pub ramp_overshoot: Option<Check>,
    pub peak: Option<Check>,
    /// Plus bas et plus haut du plateau.
    pub plateau_low: Option<Check>,
    pub plateau_high: Option<Check>,
    /// Temps de la fin de la pré-infusion à la consigne moins 1 bar.
    pub rise: Option<Check>,
    pub stop_s: Option<f64>,
    pub weight_at_stop_g: f64,
    pub final_weight_g: f64,
}

fn level_value(level: Option<Level>) -> Option<f64> {
    match level {
        Some(Level::Value(v)) => Some(f64::from(v)),
        _ => None,
    }
}

fn pressure_level(phase: &Phase) -> Option<f64> {
    level_value(phase.pump.pressure_bar)
}

impl Report {
    pub fn new(profile: &Profile, run: &Run) -> Self {
        let end_s = run
            .stop_s
            .unwrap_or_else(|| run.trace.last().map_or(0.0, |r| r.t_s));
        let rows_in = |a: f64, b: f64| run.trace.iter().filter(move |r| r.t_s >= a && r.t_s <= b);
        let mut phases = Vec::new();
        for span in &run.spans {
            let phase = &profile.phases[span.index];
            let duration_s = span.end_s - span.start_s;
            phases.push(PhaseLine {
                name: phase.name.clone(),
                kind: phase.kind,
                start_s: span.start_s,
                duration_s,
                timed_out: duration_s >= f64::from(phase.duration_s) - 0.06,
                end_pressure_bar: rows_in(span.start_s, span.end_s)
                    .next_back()
                    .map_or(0.0, |r| r.pressure_bar),
            });
        }

        let brew_bar = profile
            .phases
            .iter()
            .rev()
            .find(|p| p.kind == Kind::Brew && p.pump.control == Control::Pressure)
            .and_then(pressure_level);
        let peak_bar = run
            .trace
            .iter()
            .filter(|r| r.t_s <= end_s)
            .map(|r| r.pressure_bar)
            .fold(0.0, f64::max);

        let mut filling_hold = None;
        let mut filling_sum = (0.0, 0usize);
        let mut ramp_overshoot: Option<Check> = None;
        for span in &run.spans {
            let phase = &profile.phases[span.index];
            if phase.kind == Kind::Filling
                && phase.pump.control == Control::Flow
                && let Some(setpoint) = level_value(phase.pump.flow_ml_s)
            {
                for row in rows_in(span.start_s + 1.0, span.end_s).filter(|r| !r.flow_ml_s.is_nan())
                {
                    let error = (row.flow_ml_s - setpoint).abs();
                    let worst: f64 = filling_hold.map_or(0.0, |c: Check| c.value);
                    filling_hold = Some(Check {
                        value: worst.max(error),
                        ok: false,
                    });
                    filling_sum = (filling_sum.0 + row.flow_ml_s, filling_sum.1 + 1);
                }
            }
            if phase.kind == Kind::Ramp {
                let limit = pressure_level(phase).unwrap_or(f64::from(OPV_LIMIT_BAR));
                let over = rows_in(span.start_s, span.end_s)
                    .map(|r| r.pressure_bar - limit)
                    .fold(f64::MIN, f64::max);
                if over > f64::MIN {
                    let worst = ramp_overshoot.map_or(f64::MIN, |c| c.value);
                    ramp_overshoot = Some(Check {
                        value: worst.max(over),
                        ok: false,
                    });
                }
            }
        }
        let judge = |c: Option<Check>, ok: &dyn Fn(f64) -> bool| {
            c.map(|c| Check {
                value: c.value,
                ok: ok(c.value),
            })
        };
        let filling_hold = judge(filling_hold, &|v| v <= FILLING_TOLERANCE_ML_S);
        let ramp_overshoot = judge(ramp_overshoot, &|v| v <= RAMP_OVERSHOOT_BAR);

        let summary = brew_bar.and_then(|p| summarize(&run.trace, p - 1.0, end_s));
        let peak = brew_bar.map(|p| Check {
            value: peak_bar,
            ok: peak_bar < p + PEAK_OVER_BAR,
        });
        let plateau_low = brew_bar.zip(summary).map(|(p, s)| Check {
            value: s.plateau_low_bar,
            ok: s.plateau_low_bar >= p - PLATEAU_BELOW_BAR,
        });
        let plateau_high = brew_bar.zip(summary).map(|(p, s)| Check {
            value: s.plateau_high_bar,
            ok: s.plateau_high_bar <= p + PLATEAU_ABOVE_BAR,
        });

        // Fin de la dernière pré-infusion, ou départ de la première phase
        // après le remplissage s'il n'y en a pas.
        let pre_end = phases
            .iter()
            .rev()
            .find(|p| p.kind == Kind::Preinfusion)
            .map(|p| p.start_s + p.duration_s)
            .or_else(|| {
                phases
                    .iter()
                    .find(|p| matches!(p.kind, Kind::Ramp | Kind::Brew))
                    .map(|p| p.start_s)
            });
        let rise = brew_bar.zip(pre_end).and_then(|(p, start)| {
            run.trace
                .iter()
                .find(|r| r.t_s >= start && r.pressure_bar >= p - 1.0)
                .map(|r| {
                    let value = r.t_s - start;
                    Check {
                        value,
                        ok: (RISE_RANGE_S.0..=RISE_RANGE_S.1).contains(&value),
                    }
                })
        });

        Self {
            phases,
            brew_bar,
            summary,
            peak_bar,
            filling_hold,
            filling_mean_ml_s: (filling_sum.1 > 0).then(|| filling_sum.0 / filling_sum.1 as f64),
            ramp_overshoot,
            peak,
            plateau_low,
            plateau_high,
            rise,
            stop_s: run.stop_s,
            weight_at_stop_g: run.weight_at_stop_g,
            final_weight_g: run.final_weight_g,
        }
    }

    /// Tous les critères évaluables sont tenus.
    pub fn all_ok(&self) -> bool {
        [
            self.filling_hold,
            self.ramp_overshoot,
            self.peak,
            self.plateau_low,
            self.plateau_high,
            self.rise,
        ]
        .iter()
        .flatten()
        .all(|c| c.ok)
    }
}
