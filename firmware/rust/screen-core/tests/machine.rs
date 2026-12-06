//! Cycle de la machine : pré-chauffe, phases relayées du moteur, arrêts et
//! purge. Le moteur lui-même est testé dans le crate `brew`.

use std::sync::Arc;

use brew::{Engine, EngineParams, Inputs, Kind};
use screen_core::machine::{Config, Input, Machine, Regulation, State, StopReason};

fn config() -> Config {
    Config {
        profile: Arc::new(brew::default_profile()),
        engine: EngineParams {
            pump_min_pct: 15.0,
            pump_max_pct: 60.0,
        },
        brew_preheat_time_s: 0.0,
        purge_pump_pct: 100,
        purge_max_s: 20,
    }
}

fn input(weight_g: f32, scale_present: bool) -> Input {
    Input {
        weight_g,
        scale_present,
        ..Input::default()
    }
}

#[test]
fn thermal_preheat_then_the_phases() {
    let mut machine = Machine::new();
    let i = input(0.0, true);
    let mut c = config();
    c.brew_preheat_time_s = 2.5;
    assert!(machine.start(1000, &c, &i));
    assert_eq!(machine.state(), State::ThermalPreheat);
    assert!(machine.active());
    assert_eq!(machine.kind(), None);
    assert_eq!(machine.phase_name(), "");
    assert_eq!(machine.tick(3499, &i).pump_pct, 0);
    assert_eq!(machine.elapsed_ms(3499), 0);
    // La pré-chauffe finie, le temps d'infusion part et la première phase
    // (remplissage au débit) met la pompe en route.
    let out = machine.tick(3500, &i);
    assert!(out.pump_pct > 0);
    assert_eq!(machine.state(), State::Phases);
    assert_eq!(machine.elapsed_ms(3500), 0);
    assert_eq!(machine.elapsed_ms(4500), 1000);
    assert_eq!(machine.kind(), Some(Kind::Filling));
    assert_eq!(machine.phase_index(), Some(0));
    assert_eq!(machine.phase_name(), "remplissage");
}

#[test]
fn without_preheat_the_phases_start_at_once() {
    let mut machine = Machine::new();
    assert!(machine.start(1000, &config(), &input(0.0, true)));
    assert_eq!(machine.state(), State::Phases);
    assert_eq!(machine.kind(), Some(Kind::Filling));
    assert!(machine.weight_goal());
    assert_eq!(machine.target_weight_g(), Some(20.0));
    assert_eq!(machine.stop_weight_g(), 19.5);
}

#[test]
fn start_is_refused_without_a_scale() {
    let mut machine = Machine::new();
    assert!(!machine.start(1000, &config(), &input(0.0, false)));
    assert_eq!(machine.state(), State::Idle);
    assert!(!machine.active());
}

#[test]
fn the_machine_relays_the_engine_through_a_whole_cycle() {
    let c = config();
    let mut machine = Machine::new();
    let mut engine = Engine::new(&c.profile, c.engine, 1000);
    assert!(machine.start(1000, &c, &input(0.0, true)));

    let mut pumped_ml = 0.0f32;
    let mut pressure_bar = 0.0f32;
    let mut weight_g = 0.0f32;
    let mut pump_pct = 0.0f32;
    let mut now_ms = 1000u64;
    let mut seen_kinds = Vec::new();
    while machine.active() && now_ms < 120_000 {
        // Plant sommaire : 0,112 ml/s par %, pression en montée avec le
        // volume, goutte au-delà de 12 ml.
        let flow_ml_s = pump_pct * 0.112;
        pumped_ml += flow_ml_s * 0.05;
        pressure_bar = (pressure_bar + flow_ml_s * 0.05 * 0.4 - 0.02).clamp(0.0, 9.5);
        if pumped_ml > 12.0 {
            weight_g += flow_ml_s * 0.05 * 0.7;
        }
        now_ms += 50;
        let inputs = Input {
            weight_g,
            scale_present: true,
            pressure_bar,
            pressure_valid: true,
            pressure_sample_ms: now_ms,
            flow_ml_s,
            flow_valid: true,
            volume_ml: pumped_ml,
        };
        let expected = engine.tick(
            now_ms,
            &Inputs {
                pressure_bar: Some(pressure_bar),
                pressure_sample_ms: now_ms,
                pump_flow_ml_s: flow_ml_s,
                pumped_ml,
                weight_g: Some(weight_g),
            },
        );
        let out = machine.tick(now_ms, &inputs);
        assert_eq!(out.pump_pct, expected.pump_pct.round() as u8, "t={now_ms}");
        if expected.done.is_some() {
            assert_eq!(machine.state(), State::Finished);
            assert_eq!(out.pump_pct, 0);
        } else {
            assert_eq!(machine.regulation(), expected.regulation, "t={now_ms}");
            assert_eq!(machine.phase_index(), Some(expected.phase_index));
            assert_eq!(
                machine.pressure_setpoint_bar(),
                expected.pressure_setpoint_bar.unwrap_or(0.0)
            );
            assert_eq!(machine.cup_flow_g_s(), engine.cup_flow_g_s());
            assert_eq!(machine.kind(), Some(engine.kind()));
        }
        pump_pct = f32::from(out.pump_pct);
        if seen_kinds.last() != machine.kind().as_ref() && machine.kind().is_some() {
            seen_kinds.push(machine.kind().unwrap());
        }
    }
    assert_eq!(machine.state(), State::Finished);
    assert!(matches!(
        machine.stop_reason(),
        StopReason::TargetWeight | StopReason::PhasesDone
    ));
    // Le cycle a traversé plusieurs natures de phase.
    assert!(seen_kinds.len() >= 3, "{seen_kinds:?}");
    assert_eq!(seen_kinds[0], Kind::Filling);
    assert_eq!(machine.regulation(), Regulation::Off);
    assert!(machine.dismiss());
    assert_eq!(machine.state(), State::Idle);
    assert_eq!(machine.target_weight_g(), None);
}

#[test]
fn the_target_weight_comes_from_the_engine_with_the_stop_lead() {
    let mut machine = Machine::new();
    let mut i = input(10.0, true);
    assert!(machine.start(1000, &config(), &i));
    assert_eq!(machine.starting_weight_g(), 10.0);
    machine.tick(1050, &i);
    // 19,4 g gagnés : sous le seuil de 19,5 g.
    i.weight_g = 29.4;
    assert!(machine.tick(1100, &i).pump_pct > 0);
    assert_eq!(machine.state(), State::Phases);
    i.weight_g = 29.5;
    assert_eq!(machine.tick(1150, &i).pump_pct, 0);
    assert_eq!(machine.state(), State::Finished);
    assert_eq!(machine.stop_reason(), StopReason::TargetWeight);
}

#[test]
fn scale_lost_stops_the_cycle() {
    let mut machine = Machine::new();
    let mut i = input(10.0, true);
    assert!(machine.start(1000, &config(), &i));
    assert!(machine.tick(1050, &i).pump_pct > 0);
    i.scale_present = false;
    assert_eq!(machine.tick(1100, &i).pump_pct, 0);
    assert_eq!(machine.stop_reason(), StopReason::ScaleLost);
}

#[test]
fn a_weight_falling_by_five_grams_stops_the_cycle() {
    let mut machine = Machine::new();
    let mut i = input(10.0, true);
    assert!(machine.start(1000, &config(), &i));
    i.weight_g = 5.5;
    assert!(machine.tick(1050, &i).pump_pct > 0);
    i.weight_g = 4.9;
    assert_eq!(machine.tick(1100, &i).pump_pct, 0);
    assert_eq!(machine.stop_reason(), StopReason::ScaleLost);
}

#[test]
fn the_scale_is_watched_during_the_preheat_too() {
    let mut machine = Machine::new();
    let mut c = config();
    c.brew_preheat_time_s = 2.0;
    let mut i = input(10.0, true);
    assert!(machine.start(1000, &c, &i));
    i.scale_present = false;
    // La pré-chauffe n'a pas de tare : la perte se lit à son terme.
    assert_eq!(machine.tick(1500, &i).pump_pct, 0);
    assert_eq!(machine.state(), State::ThermalPreheat);
    assert_eq!(machine.tick(3000, &i).pump_pct, 0);
    assert_eq!(machine.stop_reason(), StopReason::ScaleLost);
}

#[test]
fn stop_and_dismiss() {
    let i = input(0.0, true);
    let mut machine = Machine::new();
    assert!(!machine.stop(1000));
    assert!(machine.start(1000, &config(), &i));
    assert!(!machine.start(1100, &config(), &i));
    assert!(machine.stop(1200));
    assert_eq!(machine.stop_reason(), StopReason::Manual);
    assert_eq!(machine.state(), State::Finished);
    assert_eq!(machine.elapsed_ms(5000), 200);
    assert!(machine.dismiss());
    assert_eq!(machine.state(), State::Idle);
    assert!(!machine.dismiss());
}

#[test]
fn stop_during_the_preheat() {
    let mut c = config();
    c.brew_preheat_time_s = 2.5;
    let i = input(0.0, true);
    let mut machine = Machine::new();
    assert!(machine.start(1000, &c, &i));
    assert!(machine.stop(1500));
    assert_eq!(machine.stop_reason(), StopReason::Manual);
    assert_eq!(machine.tick(1550, &i).pump_pct, 0);
    assert_eq!(machine.state(), State::Finished);
}

#[test]
fn purge() {
    let c = config();
    let i = input(0.0, false);
    let mut purge = Machine::new();
    assert!(purge.purge_press(1000, &c, 20_000));
    assert_eq!(purge.state(), State::Purge);
    assert_eq!(purge.tick(2000, &i).pump_pct, 100);
    assert!(purge.purge_release(2000));
    assert_eq!(purge.tick(2001, &i).pump_pct, 0);
    assert_eq!(purge.stop_reason(), StopReason::PurgeReleased);
    assert_eq!(purge.elapsed_ms(2001), 1000);
    assert_eq!(purge.elapsed_ms(10000), 1000);
    assert!(purge.purge_press(3000, &c, 20_000));
    assert_eq!(purge.tick(22999, &i).pump_pct, 100);
    assert_eq!(purge.tick(23000, &i).pump_pct, 0);
    assert_eq!(purge.stop_reason(), StopReason::PurgeTimeout);
}

#[test]
fn purge_duration_is_set_by_the_press() {
    let c = config();
    let i = input(0.0, false);
    let mut purge = Machine::new();
    assert!(purge.purge_press(1000, &c, 5000));
    assert_eq!(purge.tick(5999, &i).pump_pct, 100);
    assert_eq!(purge.tick(6000, &i).pump_pct, 0);
    assert_eq!(purge.stop_reason(), StopReason::PurgeTimeout);
    assert_eq!(purge.elapsed_ms(6000), 5000);
}

#[test]
fn a_purge_after_a_brew_has_no_weight_goal_and_no_phase() {
    let c = config();
    let mut machine = Machine::new();
    let mut i = input(0.0, true);
    assert!(machine.start(1000, &c, &i));
    machine.tick(1050, &i);
    i.weight_g = 20.0;
    machine.tick(1100, &i);
    assert_eq!(machine.stop_reason(), StopReason::TargetWeight);
    assert!(machine.weight_goal());
    // Balance éteinte avant de rincer la douche.
    assert!(machine.purge_press(3000, &c, 20_000));
    assert!(!machine.weight_goal());
    assert_eq!(machine.kind(), None);
    assert_eq!(machine.target_weight_g(), None);
    assert_eq!(machine.regulation(), Regulation::Off);
}

#[test]
fn stop_reasons_keep_their_numbers() {
    assert_eq!(StopReason::TargetWeight as u8, 2);
    assert_eq!(StopReason::Manual as u8, 3);
    assert_eq!(StopReason::ScaleLost as u8, 4);
    assert_eq!(StopReason::PurgeReleased as u8, 5);
    assert_eq!(StopReason::PurgeTimeout as u8, 6);
    assert_eq!(StopReason::PhasesDone as u8, 7);
}
