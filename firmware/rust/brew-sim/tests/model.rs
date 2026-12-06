//! Le modèle redonne des points de mesure connus, et le moteur de phases
//! tourne sur une galette uniforme.

use brew::{EngineStop, default_profile};
use brew_sim::capture::VolumePuck;
use brew_sim::engine_run::{Options, simulate};
use brew_sim::model::{MPB015, Plant, STEP_S};

/// Débit net en régime établi à pression fixée, la pompe à `pct` %.
fn steady_net(pct: f64, pressure_bar: f64) -> f64 {
    let mut plant = Plant::new(MPB015, pressure_bar, 0.0, pct);
    let mut net = 0.0;
    for _ in 0..(3.0 / STEP_S) as usize {
        net = plant.drive(pct);
    }
    net
}

#[test]
fn free_flow_of_the_pump_at_40_percent() {
    // 40 % = 1 000 tr/min × 0,36 ml/tour : 6 ml/s sans charge.
    assert!((steady_net(40.0, 0.0) - 6.0).abs() < 0.01);
}

#[test]
fn flow_at_9_bar_is_what_the_leak_leaves() {
    // La compensation rend la vitesse perdue : 1 000 tr/min à 9 bar aussi.
    // La fuite du banc vaut ≈ 5,3 ml/s à 9 bar : il reste ≈ 0,7 ml/s.
    let net = steady_net(40.0, 9.0);
    assert!((net - 0.69).abs() < 0.03, "{net}");
    // Et 35 % ne font que compenser la fuite.
    assert!(steady_net(35.0, 9.0).abs() < 0.1);
}

#[test]
fn leak_follows_the_bench_points() {
    assert!((MPB015.slip_ml_s(1.93) - 1.75).abs() < 1e-9);
    assert!((MPB015.slip_ml_s(4.95) - 3.46).abs() < 1e-9);
    assert!((MPB015.slip_ml_s(8.3) - 5.35).abs() < 1e-9);
    assert!(MPB015.slip_ml_s(0.0).abs() < 1e-9);
    assert!(MPB015.slip_ml_s(14.0) > 5.6);
}

#[test]
fn default_profile_runs_to_the_target_weight() {
    let puck = VolumePuck::uniform(6.0, 45.0, 0.3);
    let run = simulate(&default_profile(), &puck, MPB015, &Options::default());
    assert_eq!(run.stop, Some(EngineStop::TargetWeight));
    let order: Vec<usize> = run.spans.iter().map(|s| s.index).collect();
    assert_eq!(order, vec![0, 1, 2, 3]);
    assert!(run.trace.iter().all(|r| r.pressure_bar.is_finite()));
    assert!(run.weight_at_stop_g >= 19.0 && run.weight_at_stop_g < 21.0);
    assert!(run.trace.iter().map(|r| r.pressure_bar).fold(0.0, f64::max) < 11.0);
}
