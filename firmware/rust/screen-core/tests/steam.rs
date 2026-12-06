//! Mode vapeur sur le banc du cœur : entrée et sortie, refus de l'infusion et
//! de la purge, consigne à la sonde et sortie automatique.

mod common;

use common::Rig;
use screen_core::calibration::boiler_user_temperature_c;
use screen_core::config::{Config, ConfigStatus};
use screen_core::core::{
    Action, ActionCommand, ActionSource, ActionStatus, STEAM_TARGET_DEFAULT_C, STEAM_TIMEOUT_MS,
};

fn ready() -> Rig {
    let mut rig = Rig::new();
    rig.ready();
    let clock = rig.clock();
    assert_eq!(
        rig.core.put_config(clock, &Rig::ready_config()).status,
        ConfigStatus::Ok
    );
    rig.advance(4000);
    rig.take_outputs();
    rig
}

fn act(rig: &mut Rig, action: Action, source: ActionSource) -> ActionStatus {
    let clock = rig.clock();
    let status = rig
        .core
        .perform_action(clock, &ActionCommand::new(action), source)
        .status;
    rig.collect();
    status
}

fn ui(rig: &mut Rig, action: Action) -> ActionStatus {
    act(rig, action, ActionSource::Ui)
}

/// Fait passer `ms` par pas de 2 s en gardant les capteurs vivants.
fn skip(rig: &mut Rig, ms: i64) {
    for _ in 0..ms / 2000 {
        rig.now_us += 1_900_000;
        rig.advance(100);
    }
}

#[test]
fn steam_is_ui_only_and_starts_at_default_target() {
    let mut rig = ready();
    for action in [
        Action::SteamEnter,
        Action::SteamExit,
        Action::SetSteamTarget(125.0),
    ] {
        assert_eq!(
            act(&mut rig, action, ActionSource::Http),
            ActionStatus::Unavailable
        );
    }
    assert!(!rig.snapshot().steam_active);
    assert_eq!(ui(&mut rig, Action::SteamEnter), ActionStatus::Ok);
    let s = rig.snapshot();
    assert!(s.steam_active);
    assert_eq!(s.steam_target_c, STEAM_TARGET_DEFAULT_C);
    assert_eq!(s.steam_remaining_s, (STEAM_TIMEOUT_MS / 1000) as u32);
}

#[test]
fn steam_refuses_brew_purge_and_guide_until_exit() {
    let mut rig = ready();
    assert_eq!(ui(&mut rig, Action::SteamEnter), ActionStatus::Ok);
    for action in [Action::StartBrew, Action::PurgePress, Action::GuidedOpen] {
        assert_eq!(ui(&mut rig, action), ActionStatus::Unavailable);
    }
    assert_eq!(
        act(&mut rig, Action::PurgePress, ActionSource::Http),
        ActionStatus::Unavailable
    );
    // Sortie chaudière encore à 130 °C à la sonde : la purge revient tout de
    // suite pour accélérer la descente.
    rig.boiler_user_c = boiler_user_temperature_c(130.0);
    rig.advance(1000);
    assert_eq!(ui(&mut rig, Action::SteamExit), ActionStatus::Ok);
    assert!(!rig.snapshot().steam_active);
    assert_eq!(ui(&mut rig, Action::PurgePress), ActionStatus::Ok);
    assert_eq!(ui(&mut rig, Action::PurgeRelease), ActionStatus::Ok);
}

#[test]
fn steam_target_is_bounded_and_needs_steam() {
    let mut rig = ready();
    assert_eq!(
        ui(&mut rig, Action::SetSteamTarget(125.0)),
        ActionStatus::Unavailable
    );
    assert_eq!(ui(&mut rig, Action::SteamEnter), ActionStatus::Ok);
    for bad in [114.0, 136.0, f32::NAN] {
        assert_eq!(
            ui(&mut rig, Action::SetSteamTarget(bad)),
            ActionStatus::InvalidValue
        );
    }
    assert_eq!(
        ui(&mut rig, Action::SetSteamTarget(135.0)),
        ActionStatus::Ok
    );
    assert_eq!(rig.snapshot().steam_target_c, 135.0);
    // Une nouvelle entrée repart de la consigne par défaut.
    assert_eq!(ui(&mut rig, Action::SteamExit), ActionStatus::Ok);
    assert_eq!(ui(&mut rig, Action::SteamEnter), ActionStatus::Ok);
    assert_eq!(rig.snapshot().steam_target_c, STEAM_TARGET_DEFAULT_C);
}

#[test]
fn steam_regulates_on_the_sensor_target() {
    let mut rig = ready();
    // À la consigne d'infusion, la chauffe ne fait que tenir les pertes.
    let brew_power = rig.snapshot().heating_power_pct;
    assert!(rig.snapshot().brew_temperature_ready);
    assert_eq!(ui(&mut rig, Action::SteamEnter), ActionStatus::Ok);
    rig.advance(1000);
    let s = rig.snapshot();
    assert!(s.heating_power_pct > brew_power + 50.0, "{s:?}");
    assert!(!s.brew_temperature_ready);
    // 134 °C à la sonde : au-dessus du plafond de l'infusion, la vapeur
    // chauffe encore pour une consigne à 135 °C.
    assert_eq!(
        ui(&mut rig, Action::SetSteamTarget(135.0)),
        ActionStatus::Ok
    );
    rig.boiler_user_c = boiler_user_temperature_c(134.0);
    rig.advance(1000);
    assert!(rig.snapshot().heating_power_pct > 0.0);
    // À la sortie, la consigne d'infusion revient : la chaudière trop chaude
    // ne chauffe plus.
    assert_eq!(ui(&mut rig, Action::SteamExit), ActionStatus::Ok);
    rig.advance(1000);
    assert_eq!(rig.snapshot().heating_power_pct, 0.0);
}

#[test]
fn steam_ends_by_itself() {
    let mut rig = ready();
    assert_eq!(ui(&mut rig, Action::SteamEnter), ActionStatus::Ok);
    skip(&mut rig, STEAM_TIMEOUT_MS / 2);
    // Un réglage repousse l'échéance.
    assert_eq!(
        ui(&mut rig, Action::SetSteamTarget(129.0)),
        ActionStatus::Ok
    );
    skip(&mut rig, STEAM_TIMEOUT_MS - 10_000);
    assert!(rig.snapshot().steam_active);
    skip(&mut rig, 20_000);
    assert!(!rig.snapshot().steam_active);
}

#[test]
fn disabling_heating_ends_steam_and_blocks_entry() {
    let mut rig = ready();
    assert_eq!(ui(&mut rig, Action::SteamEnter), ActionStatus::Ok);
    let off = Config {
        heating_enabled: false,
        ..Rig::ready_config()
    };
    let clock = rig.clock();
    assert_eq!(rig.core.put_config(clock, &off).status, ConfigStatus::Ok);
    rig.advance(100);
    assert!(!rig.snapshot().steam_active);
    assert_eq!(ui(&mut rig, Action::SteamEnter), ActionStatus::Unavailable);
}
