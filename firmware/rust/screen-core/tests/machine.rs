//! Port de `archive/firmware/screen/test/test_machine.cpp`, bloc par bloc.

#![allow(clippy::field_reassign_with_default)]

use screen_core::config::PreinfusionMode;
use screen_core::machine::{Config, Input, Machine, Regulation, State, StopReason};

fn config() -> Config {
    Config {
        target_weight_g: 36.0,
        target_time_s: 28,
        target_pressure_bar: 9.0,
        brew_preheat_time_s: 0.0,
        filling_time_s: 1,
        filling_pressure_bar: 1.0,
        filling_pump_pct: 100,
        preinfusion_mode: PreinfusionMode::TIME,
        preinfusion_time_s: 4,
        preinfusion_pump_pct: 35,
        stop_lead_g: 4.0,
        target_flow_g_s: 0.0,
        brew_pump_pct: 100,
        purge_pump_pct: 100,
        purge_max_s: 20,
    }
}

fn input(weight_g: f32, scale_present: bool, pressure_bar: f32) -> Input {
    Input {
        weight_g,
        scale_present,
        pressure_bar,
        pressure_valid: false,
        pressure_sample_ms: 0,
        ..Input::default()
    }
}

fn valid(weight_g: f32, scale_present: bool, pressure_bar: f32) -> Input {
    Input {
        pressure_valid: true,
        ..input(weight_g, scale_present, pressure_bar)
    }
}

/// Pas de la machine avec une mesure de pression reçue à cet instant.
fn tick_sampled(machine: &mut Machine, now_ms: u64, i: &mut Input) -> u8 {
    i.pressure_sample_ms = now_ms;
    machine.tick(now_ms, i).pump_pct
}

#[test]
fn thermal_preheat_then_filling_then_preinfusion() {
    let mut machine = Machine::new();
    let i = input(0.0, false, 0.0);
    let mut c = config();
    c.brew_preheat_time_s = 2.5;
    assert!(machine.start(1000, &c, &i));
    assert_eq!(machine.state(), State::ThermalPreheat);
    assert_eq!(machine.tick(3499, &i).pump_pct, 0);
    assert_eq!(machine.elapsed_ms(3499), 0);
    assert_eq!(machine.tick(3500, &i).pump_pct, 100);
    assert_eq!(machine.state(), State::Filling);
    assert_eq!(machine.elapsed_ms(3500), 0);
    assert_eq!(machine.tick(4499, &i).pump_pct, 100);
    assert_eq!(machine.tick(4500, &i).pump_pct, 35);
}

#[test]
fn time_only_cycle_with_ramp_from_preinfusion() {
    let mut machine = Machine::new();
    let i = input(0.0, false, 0.0);
    assert!(machine.start(1000, &config(), &i));
    assert_eq!(machine.state(), State::Filling);
    assert_eq!(machine.tick(1999, &i).pump_pct, 100);
    assert_eq!(machine.tick(2000, &i).pump_pct, 35);
    assert_eq!(machine.state(), State::Preinfusion);
    assert_eq!(machine.tick(5999, &i).pump_pct, 35);
    // rampe depuis le niveau de la pré-infusion, au-dessus du plancher
    assert_eq!(machine.tick(6000, &i).pump_pct, 35);
    assert_eq!(machine.tick(6191, &i).pump_pct, 35);
    // 13 pas de 5 % en 2,5 s
    assert_eq!(machine.tick(6192, &i).pump_pct, 40);
    assert_eq!(machine.state(), State::Brew);
    assert_eq!(machine.tick(28999, &i).pump_pct, 100);
    assert_eq!(machine.tick(29000, &i).pump_pct, 0);
    assert_eq!(machine.stop_reason(), StopReason::TargetTime);
}

#[test]
fn no_preinfusion_goes_straight_to_brew() {
    let mut machine = Machine::new();
    let mut c = config();
    c.preinfusion_mode = PreinfusionMode::NONE;
    let i = input(0.0, false, 0.0);
    assert!(machine.start(1000, &c, &i));
    assert_eq!(machine.state(), State::Filling);
    assert_eq!(machine.tick(2000, &i).pump_pct, 100);
    assert_eq!(machine.state(), State::Brew);
}

#[test]
fn pressure_regulation() {
    let mut machine = Machine::new();
    let mut c = config();
    c.preinfusion_mode = PreinfusionMode::NONE;
    let mut i = valid(0.0, false, 6.9);
    assert!(machine.start(1000, &c, &i));
    // activation aux 2/3 de la cible, sans saut ni pente connue
    assert_eq!(tick_sampled(&mut machine, 2000, &mut i), 100);
    // sans nouvelle mesure, pas de nouvelle commande
    assert_eq!(machine.tick(2050, &i).pump_pct, 100);
    i.pressure_bar = 7.0;
    // intégrale 100 − 6 × 2,1 = 87,4 ; 6 × 2 + 87,4 = 99,4, intégrale
    // retenue au plafond
    assert_eq!(tick_sampled(&mut machine, 2100, &mut i), 99);
    i.pressure_bar = 8.0;
    // 5,5 bar/s sur deux intervalles : 6 × 1 + 87,85 − 0,75 × 5,5 = 89,73
    assert_eq!(tick_sampled(&mut machine, 2200, &mut i), 90);
    i.pressure_bar = 9.0;
    assert_eq!(tick_sampled(&mut machine, 2300, &mut i), 80); // 10 bar/s
    assert_eq!(tick_sampled(&mut machine, 2400, &mut i), 84); // 5 bar/s
    i.pressure_bar = 9.5;
    assert_eq!(tick_sampled(&mut machine, 2500, &mut i), 83);
    assert_eq!(tick_sampled(&mut machine, 2600, &mut i), 83);
    // pente nulle : sommet, le terme dérivé s'éteint ; −3 + 87,18 = 84,18
    assert_eq!(tick_sampled(&mut machine, 2700, &mut i), 84);
    i.pressure_valid = false;
    assert_eq!(tick_sampled(&mut machine, 2800, &mut i), 84);
    i.pressure_valid = true;
    // Bien au-dessus de la cible (6 × 16 bar dépassent l'intégrale) : le PI
    // plafonne à MINIMUM_BREW_PUMP_PCT.
    i.pressure_bar = 25.0;
    let mut now = 3000;
    while now <= 5000 {
        assert_eq!(tick_sampled(&mut machine, now, &mut i), 15);
        now += 100;
    }
    i.pressure_bar = 9.0;
    tick_sampled(&mut machine, 5100, &mut i);
    tick_sampled(&mut machine, 5200, &mut i);
    // pas de windup à la borne basse : l'intégrale est restée à 87,18
    assert_eq!(tick_sampled(&mut machine, 5300, &mut i), 87);
}

#[test]
fn derivative_cuts_a_fast_rise_before_the_target() {
    // Montée du 15/11 sur la pompe à engrenage : ≈ 6,7 bar/s de 6 à 9 bar.
    // Sans anticipation, la commande resterait à 100 % jusqu'à 6,9 bar.
    let mut machine = Machine::new();
    let mut c = config();
    c.preinfusion_mode = PreinfusionMode::NONE;
    let mut i = valid(0.0, false, 4.7);
    assert!(machine.start(1000, &c, &i));
    assert_eq!(tick_sampled(&mut machine, 2000, &mut i), 100);
    i.pressure_bar = 5.4;
    assert_eq!(tick_sampled(&mut machine, 2100, &mut i), 100); // sous 6 bar
    i.pressure_bar = 6.2;
    // activation : P + I reprend 100 %, le terme dérivé (7,5 bar/s) en
    // retire 5,6
    assert_eq!(tick_sampled(&mut machine, 2200, &mut i), 94);
    i.pressure_bar = 6.9;
    // 6 × 2,1 + 84,15 − 0,75 × 7,5 = 91,12
    assert_eq!(tick_sampled(&mut machine, 2300, &mut i), 91);
}

#[test]
fn derivative_stops_at_the_first_pressure_peak() {
    // Sur le plateau, le terme dérivé entretenait une oscillation de 0,8 s :
    // passé le premier sommet, seul le PI règle, même si la pression remonte
    // vite.
    let mut machine = Machine::new();
    let mut c = config();
    c.preinfusion_mode = PreinfusionMode::NONE;
    let mut i = valid(0.0, false, 8.0);
    assert!(machine.start(1000, &c, &i));
    assert_eq!(tick_sampled(&mut machine, 2000, &mut i), 100); // activation
    i.pressure_bar = 9.0;
    tick_sampled(&mut machine, 2100, &mut i);
    i.pressure_bar = 8.8;
    // 4 bar/s sur deux intervalles : le terme dérivé agit encore
    // 6 × 0,2 + 94,09 − 0,75 × 4 = 92,29
    assert_eq!(tick_sampled(&mut machine, 2200, &mut i), 92);
    i.pressure_bar = 8.6;
    // −2 bar/s : sommet passé ; 6 × 0,4 + 94,27 = 96,67
    assert_eq!(tick_sampled(&mut machine, 2300, &mut i), 97);
    i.pressure_bar = 9.0;
    tick_sampled(&mut machine, 2400, &mut i);
    i.pressure_bar = 9.6;
    // +5 bar/s, sans effet (il retirerait 3,75 %) : −6 × 0,6 + 94,00 = 90,40
    assert_eq!(tick_sampled(&mut machine, 2500, &mut i), 90);
}

#[test]
fn pressure_regulation_waits_for_two_thirds_of_a_low_target() {
    let mut machine = Machine::new();
    let mut c = config();
    c.preinfusion_mode = PreinfusionMode::NONE;
    c.target_pressure_bar = 6.0;
    // Mesures espacées de 300 ms : la pente s'étale au-delà de 400 ms et
    // le terme dérivé reste nul.
    let mut i = valid(0.0, false, 3.5);
    assert!(machine.start(1000, &c, &i));
    assert_eq!(tick_sampled(&mut machine, 2000, &mut i), 100);
    i.pressure_bar = 3.8;
    assert_eq!(tick_sampled(&mut machine, 2300, &mut i), 100); // 3 bar passés, sous 4 bar : pas de PI
    i.pressure_bar = 4.3;
    assert_eq!(tick_sampled(&mut machine, 2600, &mut i), 100); // activation sans saut
    i.pressure_bar = 7.0;
    // −6 × 1 + 89,8 − 4,5 × 1 × 0,3 = 82,45
    assert_eq!(tick_sampled(&mut machine, 2900, &mut i), 82);
}

#[test]
fn intermittent_pressure_integrates_real_elapsed_time() {
    // Après une indisponibilité durable, l'intégrale reprend sur le vrai temps
    // écoulé, borné à 400 ms, plutôt que de perdre les corrections sautées.
    let mut machine = Machine::new();
    let mut c = config();
    c.preinfusion_mode = PreinfusionMode::NONE;
    let mut i = valid(0.0, false, 7.0);
    assert!(machine.start(1000, &c, &i));
    assert_eq!(tick_sampled(&mut machine, 2000, &mut i), 100); // activation
    i.pressure_bar = 10.0;
    let after_jump = tick_sampled(&mut machine, 2100, &mut i);
    i.pressure_valid = false;
    assert_eq!(tick_sampled(&mut machine, 2300, &mut i), after_jump);
    assert_eq!(tick_sampled(&mut machine, 2600, &mut i), after_jump);
    assert_eq!(tick_sampled(&mut machine, 3000, &mut i), after_jump);
    i.pressure_valid = true;
    // la pente est trop étalée pour compter ; seule l'intégrale avance, de
    // −4,5 %/(bar·s) × 1 bar × 0,4 s : −6 + 87,55 − 1,8 = 79,75
    assert_eq!(tick_sampled(&mut machine, 3100, &mut i), 80);
}

#[test]
fn ramp_never_starts_below_the_minimum() {
    let mut machine = Machine::new();
    let mut c = config();
    c.preinfusion_pump_pct = 5;
    let i = input(0.0, false, 0.0);
    assert!(machine.start(1000, &c, &i));
    assert_eq!(machine.tick(2000, &i).pump_pct, 5);
    // la rampe part du plancher, pas du niveau de pause : 17 pas de 5 %
    assert_eq!(machine.tick(6000, &i).pump_pct, 15);
    assert_eq!(machine.tick(6146, &i).pump_pct, 15);
    assert_eq!(machine.tick(6147, &i).pump_pct, 20);
}

#[test]
fn safe_direct_config_never_below_minimum() {
    let mut machine = Machine::new();
    let mut c = config();
    c.preinfusion_mode = PreinfusionMode::NONE;
    c.brew_pump_pct = 5;
    let i = valid(0.0, false, 10.0);
    assert!(machine.start(1000, &c, &i));
    assert_eq!(machine.tick(2000, &i).pump_pct, 15);
    assert_eq!(machine.tick(2200, &i).pump_pct, 15);
}

#[test]
fn fast_preinfusion_keeps_its_start_level() {
    let mut machine = Machine::new();
    let mut c = config();
    c.preinfusion_pump_pct = 80;
    let i = input(0.0, false, 0.0);
    assert!(machine.start(1000, &c, &i));
    assert_eq!(machine.tick(2000, &i).pump_pct, 80);
    // au-dessus du minimum : départ inchangé
    assert_eq!(machine.tick(6000, &i).pump_pct, 80);
    assert_eq!(machine.state(), State::Brew);
}

#[test]
fn first_drop_ends_weight_preinfusion() {
    let mut c = config();
    c.preinfusion_mode = PreinfusionMode::WEIGHT;
    let mut machine = Machine::new();
    let mut i = input(10.0, true, 0.0);
    assert!(machine.start(1000, &c, &i));
    assert_eq!(machine.tick(2000, &i).pump_pct, 35);
    i.weight_g = 10.09;
    assert_eq!(machine.tick(2100, &i).pump_pct, 35);
    i.weight_g = 10.1;
    // début de rampe après la première goutte
    assert_eq!(machine.tick(2200, &i).pump_pct, 35);
    assert_eq!(machine.state(), State::Brew);

    // Sans balance, la pré-infusion par poids est ignorée.
    let mut missing_scale = Machine::new();
    let i = input(0.0, false, 0.0);
    assert!(missing_scale.start(1000, &c, &i));
    assert_eq!(missing_scale.tick(2000, &i).pump_pct, 100);
    assert_eq!(missing_scale.state(), State::Brew);

    // Temps + poids : la pression ne termine pas la pré-infusion.
    c.preinfusion_mode = PreinfusionMode::TIME | PreinfusionMode::WEIGHT;
    let mut combined = Machine::new();
    let mut i = input(10.0, true, 0.0);
    assert!(combined.start(1000, &c, &i));
    assert_eq!(combined.tick(2000, &i).pump_pct, 35);
    i.pressure_bar = 9.0;
    assert_eq!(combined.tick(2100, &i).pump_pct, 35);
    assert_eq!(combined.state(), State::Preinfusion);
    i.weight_g = 10.1;
    assert_eq!(combined.tick(2200, &i).pump_pct, 35);
    assert_eq!(combined.state(), State::Brew);
}

#[test]
fn a_scale_shift_during_filling_does_not_end_the_preinfusion() {
    let mut c = config();
    c.preinfusion_mode = PreinfusionMode::TIME | PreinfusionMode::WEIGHT;
    let mut machine = Machine::new();
    let mut i = input(-0.5, true, 0.0);
    assert!(machine.start(1000, &c, &i));
    assert_eq!(machine.tick(1100, &i).pump_pct, 100);
    // La cellule saute de +0,6 g au départ de la pompe, rien en tasse.
    i.weight_g = 0.1;
    assert_eq!(machine.tick(1500, &i).pump_pct, 100);
    assert_eq!(machine.state(), State::Filling);
    // La référence de la goutte est prise à l'entrée en pré-infusion.
    assert_eq!(machine.tick(2000, &i).pump_pct, 35);
    assert_eq!(machine.state(), State::Preinfusion);
    i.weight_g = 0.19;
    assert_eq!(machine.tick(2100, &i).pump_pct, 35);
    assert_eq!(machine.state(), State::Preinfusion);
    // La première goutte compte depuis le début de la pré-infusion.
    i.weight_g = 0.2;
    machine.tick(2200, &i);
    assert_eq!(machine.state(), State::Brew);
}

#[test]
fn the_preinfusion_reads_the_smoothed_cell_weight() {
    let mut c = config();
    c.preinfusion_mode = PreinfusionMode::TIME | PreinfusionMode::WEIGHT;
    let mut machine = Machine::new();
    let mut i = input(0.0, true, 0.0);
    i.drop_weight_g = Some(0.0);
    assert!(machine.start(1000, &c, &i));
    assert_eq!(machine.tick(2000, &i).pump_pct, 35);
    assert_eq!(machine.state(), State::Preinfusion);
    // Une conversion isolée à +0,15 g, la moyenne à +0,02 g : rien en tasse.
    i.weight_g = 0.15;
    i.drop_weight_g = Some(0.02);
    assert_eq!(machine.tick(2100, &i).pump_pct, 35);
    assert_eq!(machine.state(), State::Preinfusion);
    // La moyenne franchit +0,1 g : première goutte.
    i.weight_g = 0.08;
    i.drop_weight_g = Some(0.1);
    machine.tick(2200, &i);
    assert_eq!(machine.state(), State::Brew);
}

#[test]
fn the_preinfusion_reference_is_the_smoothed_weight_at_its_start() {
    let mut c = config();
    c.preinfusion_mode = PreinfusionMode::TIME | PreinfusionMode::WEIGHT;
    let mut machine = Machine::new();
    let mut i = input(0.0, true, 0.0);
    i.drop_weight_g = Some(0.0);
    assert!(machine.start(1000, &c, &i));
    machine.tick(1100, &i);
    // Conversion basse au passage en pré-infusion, moyenne au niveau.
    i.weight_g = -0.1;
    i.drop_weight_g = Some(0.0);
    assert_eq!(machine.tick(2000, &i).pump_pct, 35);
    i.weight_g = 0.05;
    i.drop_weight_g = Some(0.05);
    machine.tick(2100, &i);
    assert_eq!(machine.state(), State::Preinfusion);
}

#[test]
fn weight_goal_stops_ahead_of_the_target_by_the_stop_lead() {
    let c = config();
    let mut weighted = Machine::new();
    let mut i = input(10.0, true, 0.0);
    assert!(weighted.start(1000, &c, &i));
    assert!(weighted.weight_goal());
    assert_eq!(weighted.tick(2000, &i).pump_pct, 35);
    i.weight_g = 46.0;
    assert_eq!(weighted.tick(2100, &i).pump_pct, 0);
    assert_eq!(weighted.stop_reason(), StopReason::TargetWeight);

    assert_eq!(weighted.stop_weight_g(), 32.0);

    // Sans avance, la pompe s'arrête à la cible.
    let mut c = config();
    c.stop_lead_g = 0.0;
    c.preinfusion_time_s = 0;
    let mut exact = Machine::new();
    let mut i = input(10.0, true, 0.0);
    assert!(exact.start(1000, &c, &i));
    assert_eq!(exact.tick(2000, &i).pump_pct, 100);
    i.weight_g = 42.0;
    assert_eq!(exact.tick(2100, &i).pump_pct, 100);
    assert_eq!(exact.state(), State::Brew);
    i.weight_g = 46.0;
    assert_eq!(exact.tick(2200, &i).pump_pct, 0);
    assert_eq!(exact.stop_reason(), StopReason::TargetWeight);
}

#[test]
fn scale_lost_stops_the_cycle() {
    let c = config();
    let mut lost = Machine::new();
    let mut i = input(10.0, true, 0.0);
    assert!(lost.start(1000, &c, &i));
    assert_eq!(lost.tick(2000, &i).pump_pct, 35);
    i.scale_present = false;
    assert_eq!(lost.tick(2100, &i).pump_pct, 0);
    assert_eq!(lost.stop_reason(), StopReason::ScaleLost);
}

#[test]
fn filling_ends_on_absolute_pressure() {
    let mut c = config();
    c.filling_time_s = 10;
    let mut filling_pressure = Machine::new();
    // pression résiduelle au repos
    let mut i = valid(0.0, false, 1.44);
    assert!(filling_pressure.start(1000, &c, &i));
    assert_eq!(filling_pressure.tick(1500, &i).pump_pct, 100); // garde : ignorée
    i.pressure_bar = 0.26;
    assert_eq!(filling_pressure.tick(2000, &i).pump_pct, 100);
    i.pressure_bar = 1.25;
    assert_eq!(filling_pressure.tick(2300, &i).pump_pct, 100); // paquet isolé au-dessus
    i.pressure_bar = 0.40;
    assert_eq!(filling_pressure.tick(2400, &i).pump_pct, 100); // retombé : confirmation remise à zéro
    i.pressure_bar = 0.99;
    assert_eq!(filling_pressure.tick(2500, &i).pump_pct, 100); // sous le seuil
    i.pressure_bar = 1.0;
    assert_eq!(filling_pressure.tick(2600, &i).pump_pct, 100);
    assert_eq!(filling_pressure.tick(2749, &i).pump_pct, 100);
    assert_eq!(filling_pressure.tick(2750, &i).pump_pct, 35); // 150 ms à 1 bar ou plus
    assert_eq!(filling_pressure.state(), State::Preinfusion);

    let mut lost_measure = Machine::new();
    let mut i = valid(0.0, false, 0.26);
    assert!(lost_measure.start(1000, &c, &i));
    assert_eq!(lost_measure.tick(2000, &i).pump_pct, 100);
    i.pressure_bar = 1.1;
    assert_eq!(lost_measure.tick(2100, &i).pump_pct, 100);
    i.pressure_valid = false;
    assert_eq!(lost_measure.tick(2200, &i).pump_pct, 100); // mesure perdue : pas de sortie
    i.pressure_valid = true;
    assert_eq!(lost_measure.tick(2300, &i).pump_pct, 100);
    assert_eq!(lost_measure.tick(2449, &i).pump_pct, 100);
    assert_eq!(lost_measure.tick(2450, &i).pump_pct, 35);
    assert_eq!(lost_measure.state(), State::Preinfusion);

    // Pression jamais atteinte : la durée sert de secours.
    let mut timeout = Machine::new();
    let i = valid(0.0, false, 0.40);
    assert!(timeout.start(1000, &c, &i));
    assert_eq!(timeout.tick(10999, &i).pump_pct, 100);
    assert_eq!(timeout.tick(11000, &i).pump_pct, 35);
    assert_eq!(timeout.state(), State::Preinfusion);
}

#[test]
fn purge() {
    let c = config();
    let i = valid(0.0, false, 0.40);
    let mut purge = Machine::new();
    assert!(purge.purge_press(1000, &c, 20_000));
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
    let i = valid(0.0, false, 0.40);
    let mut purge = Machine::new();
    assert!(purge.purge_press(1000, &c, 5000));
    assert_eq!(purge.tick(5999, &i).pump_pct, 100);
    assert_eq!(purge.tick(6000, &i).pump_pct, 0);
    assert_eq!(purge.stop_reason(), StopReason::PurgeTimeout);
    assert_eq!(purge.elapsed_ms(6000), 5000);
}

#[test]
fn purge_after_weighted_brew_has_no_weight_goal() {
    let c = config();
    let mut machine = Machine::new();
    let mut i = input(0.0, true, 0.0);
    assert!(machine.start(1000, &c, &i));
    i.weight_g = 36.0;
    machine.tick(2000, &i);
    assert_eq!(machine.stop_reason(), StopReason::TargetWeight);
    assert!(machine.weight_goal());
    // balance éteinte avant de rincer la douche
    assert!(machine.purge_press(3000, &c, 20_000));
    assert!(!machine.weight_goal());
}

#[test]
fn stop_and_dismiss() {
    let c = config();
    let i = input(0.0, false, 0.0);
    let mut machine = Machine::new();
    assert!(!machine.stop(1000));
    assert!(machine.start(1000, &c, &i));
    assert!(!machine.start(1100, &c, &i));
    assert!(machine.stop(1200));
    assert_eq!(machine.stop_reason(), StopReason::Manual);
    assert_eq!(machine.state(), State::Finished);
    assert!(machine.dismiss());
    assert_eq!(machine.state(), State::Idle);
    assert!(!machine.dismiss());
}

/// Infusion directe (sans pré-infusion), balance présente, débit visé
/// `target_flow_g_s`, arrivée en infusion à 2000 ms, déjà sous 8,8 bar : une
/// montée sans volume Digmesa correspondant fausserait la compliance.
fn brewing_with_flow_target(target_flow_g_s: f32) -> (Machine, Input) {
    let mut machine = Machine::new();
    let mut c = config();
    c.preinfusion_mode = PreinfusionMode::NONE;
    c.target_flow_g_s = target_flow_g_s;
    let mut i = valid(0.0, true, 8.8);
    assert!(machine.start(1000, &c, &i));
    tick_sampled(&mut machine, 2000, &mut i);
    assert_eq!(machine.state(), State::Brew);
    (machine, i)
}

/// Plateau stable : pression, débit amont et poids qui suit le débit.
fn hold_plateau(machine: &mut Machine, i: &mut Input, from_ms: u64, to_ms: u64, flow_ml_s: f32) {
    let mut now = from_ms;
    while now <= to_ms {
        i.flow_ml_s = flow_ml_s;
        i.flow_valid = true;
        i.volume_ml += flow_ml_s * 0.1;
        i.weight_g += flow_ml_s * 0.1;
        tick_sampled(machine, now, i);
        now += 100;
    }
}

#[test]
fn flow_target_zero_keeps_the_pressure_target() {
    let (mut machine, mut i) = brewing_with_flow_target(0.0);
    i.pressure_bar = 8.8;
    i.weight_g = 1.0;
    hold_plateau(&mut machine, &mut i, 2100, 12_000, 2.0);
    assert!(!machine.flow_control_active());
    assert_eq!(machine.pressure_setpoint_bar(), 9.0);
}

#[test]
fn flow_control_waits_for_the_first_drop() {
    let (mut machine, mut i) = brewing_with_flow_target(1.2);
    i.pressure_bar = 8.8;
    // Le Digmesa compte le remplissage du groupe : 4 ml/s sans goutte.
    let mut now = 2100;
    while now <= 4000 {
        i.flow_ml_s = 4.0;
        i.flow_valid = true;
        tick_sampled(&mut machine, now, &mut i);
        now += 100;
    }
    assert!(!machine.flow_control_active());
    assert_eq!(machine.pressure_setpoint_bar(), 9.0);
    i.weight_g = 0.3;
    tick_sampled(&mut machine, 4100, &mut i);
    assert!(machine.flow_control_active());
}

#[test]
fn flow_control_waits_for_ninety_percent_of_the_ceiling() {
    let (mut machine, mut i) = brewing_with_flow_target(1.2);
    // Galette qui laisse passer tôt : la goutte tombe à 5 bar, la pompe
    // reste en pression seule jusqu'à 8,1 bar.
    i.pressure_bar = 5.0;
    i.weight_g = 0.3;
    let mut now = 2100;
    while now <= 4000 {
        hold_plateau(&mut machine, &mut i, now, now, 2.0);
        i.pressure_bar += 0.15;
        now += 100;
    }
    assert!(i.pressure_bar < 8.1);
    assert!(!machine.flow_control_active());
    assert_ne!(machine.regulation(), Regulation::Flow);
    assert_eq!(machine.pressure_setpoint_bar(), 9.0);
    i.pressure_bar = 8.1;
    hold_plateau(&mut machine, &mut i, 4100, 4100, 2.0);
    assert!(machine.flow_control_active());
    // Démarrée, elle garde la main sous le seuil.
    i.pressure_bar = 7.0;
    hold_plateau(&mut machine, &mut i, 4200, 6000, 2.0);
    assert!(machine.flow_control_active());
}

#[test]
fn flow_control_holds_the_floor_at_two_thirds_of_the_ceiling() {
    let (mut machine, mut i) = brewing_with_flow_target(1.2);
    i.pressure_bar = 8.8;
    i.weight_g = 0.3;
    // 1,8 ml/s sous 8,8 bar : 1,2 g/s demanderaient ≈ 5,9 bar, sous le
    // plancher de 6 bar. 19 s restent sous les 32 g d'arrêt.
    let mut now = 2100;
    while now <= 19_000 {
        hold_plateau(&mut machine, &mut i, now, now, 1.8);
        assert!(machine.pressure_setpoint_bar() >= 6.0 - 1e-4);
        now += 100;
    }
    assert_eq!(machine.state(), State::Brew);
    let setpoint = machine.pressure_setpoint_bar();
    assert!((setpoint - 6.0).abs() < 1e-4, "consigne {setpoint}");
    assert_eq!(machine.regulation(), Regulation::FlowFloor);
}

#[test]
fn the_floor_follows_a_low_ceiling() {
    let mut machine = Machine::new();
    let mut c = config();
    c.preinfusion_mode = PreinfusionMode::NONE;
    c.target_flow_g_s = 2.5;
    c.target_pressure_bar = 4.5;
    c.target_weight_g = 200.0;
    let mut i = valid(0.0, true, 4.4);
    assert!(machine.start(1000, &c, &i));
    tick_sampled(&mut machine, 2000, &mut i);
    i.weight_g = 0.3;
    // 4 g/s sous 4,4 bar : 2,5 g/s demanderaient 2,75 bar, sous le
    // plancher de 3 bar.
    hold_plateau(&mut machine, &mut i, 2100, 25_000, 4.0);
    assert!(machine.flow_control_active());
    let setpoint = machine.pressure_setpoint_bar();
    assert!((setpoint - 3.0).abs() < 1e-4, "consigne {setpoint}");
    assert_eq!(machine.regulation(), Regulation::FlowFloor);
}

#[test]
fn regulation_and_cup_flow_follow_the_brew() {
    let mut machine = Machine::new();
    let mut c = config();
    c.target_flow_g_s = 1.2;
    let mut i = valid(0.0, true, 1.0);
    assert!(machine.start(1000, &c, &i));
    assert_eq!(machine.regulation(), Regulation::None);
    // Remplissage d'une seconde et pré-infusion de 4 s à 35 % : la rampe
    // part de là.
    tick_sampled(&mut machine, 2000, &mut i);
    tick_sampled(&mut machine, 6000, &mut i);
    assert_eq!(machine.state(), State::Brew);
    assert_eq!(machine.regulation(), Regulation::Ramp);
    assert_eq!(machine.cup_flow_g_s(), None);
    // Le PI prend la main à 6 bar ; la goutte tombe, mais sous 8,1 bar.
    i.pressure_bar = 7.0;
    hold_plateau(&mut machine, &mut i, 6100, 6500, 1.4);
    assert!(i.weight_g >= 0.3);
    assert_eq!(machine.regulation(), Regulation::Pressure);
    i.pressure_bar = 8.8;
    hold_plateau(&mut machine, &mut i, 6600, 9000, 1.4);
    assert_eq!(machine.regulation(), Regulation::Flow);
    let cup = machine.cup_flow_g_s().expect("débit estimé");
    assert!((cup - 1.4).abs() < 0.05, "débit {cup}");
    machine.stop(9100);
    assert_eq!(machine.regulation(), Regulation::None);
    assert_eq!(machine.cup_flow_g_s(), None);
}

#[test]
fn flow_control_lowers_the_pressure_of_a_permeable_puck() {
    let (mut machine, mut i) = brewing_with_flow_target(1.2);
    i.pressure_bar = 8.8;
    i.weight_g = 0.3;
    // 1,5 ml/s sous 8,8 bar : 5,9 bar·s/g, 1,2 g/s demandent ≈ 7,0 bar.
    // L'échelon de 9 à 7,0 bar fait passer la consigne sous la cible avant
    // qu'elle s'y pose, avant les 32 g d'arrêt.
    hold_plateau(&mut machine, &mut i, 2100, 21_000, 1.5);
    let setpoint = machine.pressure_setpoint_bar();
    assert!(
        (setpoint - 8.8 / 1.5 * 1.2).abs() < 0.1,
        "consigne {setpoint}"
    );
}

#[test]
fn flow_control_never_exceeds_the_pressure_target() {
    let (mut machine, mut i) = brewing_with_flow_target(1.6);
    i.pressure_bar = 8.9;
    i.weight_g = 0.3;
    // Galette serrée : 1,0 g/s sous 8,9 bar, il faudrait 14 bar.
    let mut now = 2100;
    while now <= 12_000 {
        hold_plateau(&mut machine, &mut i, now, now, 1.0);
        assert!(machine.pressure_setpoint_bar() <= 9.0);
        now += 100;
    }
    assert!(machine.pressure_setpoint_bar() > 8.99);
}

#[test]
fn flow_control_needs_the_scale() {
    let mut machine = Machine::new();
    let mut c = config();
    c.preinfusion_mode = PreinfusionMode::NONE;
    c.target_flow_g_s = 1.2;
    let mut i = valid(0.0, false, 1.0);
    assert!(machine.start(1000, &c, &i));
    tick_sampled(&mut machine, 2000, &mut i);
    i.pressure_bar = 8.8;
    hold_plateau(&mut machine, &mut i, 2100, 12_000, 1.8);
    assert!(!machine.flow_control_active());
    assert_eq!(machine.pressure_setpoint_bar(), 9.0);
}

#[test]
fn lower_setpoint_lowers_the_pump_command() {
    let plateau_command = |target_flow_g_s: f32| {
        let (mut machine, mut i) = brewing_with_flow_target(target_flow_g_s);
        i.pressure_bar = 8.8;
        i.weight_g = 0.3;
        hold_plateau(&mut machine, &mut i, 2100, 8000, 1.8);
        tick_sampled(&mut machine, 8100, &mut i)
    };
    assert!(plateau_command(1.2) < plateau_command(0.0));
}

#[test]
fn flow_control_follows_the_scale_while_the_puck_absorbs() {
    let (mut machine, mut i) = brewing_with_flow_target(1.2);
    i.pressure_bar = 8.8;
    i.weight_g = 0.3;
    // La galette absorbe : 3 ml/s entrent, 1,2 g/s seulement en tasse, le
    // débit visé. La consigne ne doit pas s'effondrer.
    let mut now = 2100;
    while now <= 8000 {
        i.flow_ml_s = 3.0;
        i.flow_valid = true;
        i.volume_ml += 0.3;
        i.weight_g += 0.12;
        tick_sampled(&mut machine, now, &mut i);
        now += 100;
    }
    let setpoint = machine.pressure_setpoint_bar();
    assert!(setpoint > 8.6, "consigne {setpoint}");
}

#[test]
fn flow_control_tracks_a_puck_that_opens() {
    let (mut machine, mut i) = brewing_with_flow_target(1.2);
    i.weight_g = 0.3;
    // La pression rejoint la consigne en 0,5 s et la galette s'ouvre : sa
    // résistance baisse de 0,1 bar·s/g par seconde, la pression voulue de
    // 0,12 bar/s. Un premier ordre de 2 s resterait 0,24 bar au-dessus. Le
    // Digmesa compte aussi l'eau qui comprime le circuit.
    let mut now = 2100;
    // De 7 à 5,2 bar·s/g : la pression voulue reste au-dessus du plancher.
    let mut resistance = 7.0;
    i.pressure_bar = 6.0;
    while now <= 20_000 {
        let previous_bar = i.pressure_bar;
        i.pressure_bar += (machine.pressure_setpoint_bar() - i.pressure_bar) * 0.2;
        let puck_g_s = i.pressure_bar / resistance;
        i.flow_ml_s = puck_g_s + 0.45 * (i.pressure_bar - previous_bar) / 0.1;
        i.flow_valid = true;
        i.volume_ml += i.flow_ml_s * 0.1;
        i.weight_g += puck_g_s * 0.1;
        tick_sampled(&mut machine, now, &mut i);
        resistance -= 0.01;
        now += 100;
    }
    let wanted = resistance * 1.2;
    let setpoint = machine.pressure_setpoint_bar();
    assert!(
        (setpoint - wanted).abs() < 0.1,
        "consigne {setpoint}, voulue {wanted}"
    );
}
