//! Calage : l'ancien régulateur sur le modèle Rust redonne les métriques du
//! simulateur Python sur les douze infusions à la pompe à engrenage. Les
//! captures ne sont pas versionnées : sans elles, le test se passe.

use std::path::Path;

use brew_sim::capture::{Capture, TimePuck, gear_captures};
use brew_sim::legacy::{Config, Options, simulate_shot};
use brew_sim::metrics::summarize;
use brew_sim::model::MPB015;
use brew_sim::reference::REFERENCES;

#[test]
fn legacy_regulator_matches_the_python_simulator() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../captures");
    let captures = gear_captures(&dir);
    if captures.is_empty() {
        eprintln!("captures absentes, calage non vérifié");
        return;
    }
    assert_eq!(captures.len(), 12);
    let opts = Options {
        noise_bar: 0.0,
        ..Default::default()
    };
    for path in captures {
        let cap = Capture::load(&path).unwrap();
        let puck = TimePuck::from_capture(&cap, &MPB015, opts.scale_delay_s).unwrap();
        for target in [0.0, 1.2] {
            let config = Config {
                target_pressure_bar: puck.target_pressure_bar,
                target_flow_g_s: target,
                ..Default::default()
            };
            let shot = simulate_shot(&puck, MPB015, config, &opts);
            let s = summarize(&shot.trace, 8.0, shot.stop_s).unwrap();
            let r = REFERENCES
                .iter()
                .find(|r| r.capture == cap.name && r.target_g_s == target)
                .unwrap();
            let name = &cap.name;
            assert!(
                (s.peak_bar - r.peak_bar).abs() <= 0.05,
                "{name} {target} pic"
            );
            assert!(
                (s.plateau_low_bar - r.plateau_low_bar).abs() <= 0.05,
                "{name} {target} min"
            );
            assert!(
                (s.plateau_mean_bar - r.plateau_mean_bar).abs() <= 0.05,
                "{name} {target} moy"
            );
            assert!(
                (s.plateau_high_bar - r.plateau_high_bar).abs() <= 0.05,
                "{name} {target} max"
            );
            assert!(
                (shot.stop_s - r.stop_s).abs() <= 0.5,
                "{name} {target} arrêt"
            );
        }
    }
}
