//! Profil d'infusion : `GET`/`PUT /profile`, actions `SetTargetWeight` et
//! `SetStopLead`, refus de démarrage sans balance, et en-tête de la capture
//! HF.

#![allow(clippy::field_reassign_with_default)]

mod common;

use common::Rig;
use protocol::FIRMWARE_VERSION;
use screen_core::config::{ConfigManager, ConfigStatus};
use screen_core::core::{Action, ActionCommand, ActionSource, ActionStatus};
use screen_core::hf_capture::{self, View};
use screen_core::http::{
    HttpResponse, MAX_BODY, handle_get_profile, handle_put_profile, hf_capture_document,
};
use screen_core::json::{self, Json};

fn put(rig: &mut Rig, body: &[u8]) -> HttpResponse {
    let clock = rig.clock();
    handle_put_profile(&mut rig.core, clock, body)
}

fn body_of(profile: &brew::Profile) -> String {
    serde_json::to_string(profile).unwrap()
}

fn field_of(response: &HttpResponse) -> Option<String> {
    let root = json::parse(response.body.as_bytes())?;
    root.get("field").and_then(Json::as_str).map(str::to_string)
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

/// Machine prête à infuser, balance à 0 g, sans pré-chauffe.
fn prepared_rig() -> Rig {
    let mut rig = Rig::new();
    rig.ready();
    rig.attach_scale(0.0);
    let clock = rig.clock();
    assert_eq!(
        rig.core.put_config(clock, &Rig::ready_config()).status,
        ConfigStatus::Ok
    );
    rig.advance(4000);
    assert!(rig.snapshot().brew_temperature_ready);
    rig
}

// --- GET /profile -------------------------------------------------------------

#[test]
fn get_profile_serves_the_default_profile_in_compact_json() {
    let rig = Rig::new();
    let response = handle_get_profile(&rig.core);
    assert_eq!(response.status, "200 OK");
    assert!(!response.body.contains('\n') && !response.body.contains(": "));
    assert!(response.body.len() < MAX_BODY);
    let profile: brew::Profile = serde_json::from_str(&response.body).unwrap();
    assert_eq!(profile, brew::default_profile());
    assert_eq!(profile.validate(), Ok(()));
}

// --- PUT /profile -------------------------------------------------------------

#[test]
fn put_profile_replaces_it_persists_and_serves_it_back() {
    let mut rig = Rig::new();
    let before = rig.core.config().revision;
    let writes = rig.core.store.writes;
    let mut profile = brew::default_profile();
    profile.name = "turbo shot".into();
    profile.stop_lead_g = 4.0;
    profile.temperature_c = 88.0;
    let response = put(&mut rig, body_of(&profile).as_bytes());
    assert_eq!(response.status, "200 OK");
    assert_eq!(response.body, handle_get_profile(&rig.core).body);
    assert_eq!(*rig.core.config().profile, profile);
    assert_eq!(rig.core.config().revision, before + 1);
    assert_eq!(rig.core.store.writes, writes + 1);
    // Relu de la NVS, identique.
    let mut store = rig.core.store.clone();
    assert_eq!(
        ConfigManager::init(&mut store).0.get().profile,
        rig.core.config().profile
    );
    // La consigne de chauffe suit le profil.
    assert_eq!(rig.core.config().brew_temperature_c(), 88.0);
    // Le même profil n'écrit rien.
    assert_eq!(put(&mut rig, body_of(&profile).as_bytes()).status, "200 OK");
    assert_eq!(rig.core.store.writes, writes + 1);
}

#[test]
fn put_profile_is_all_or_nothing() {
    let mut rig = Rig::new();
    let before = rig.core.config().clone();
    let writes = rig.core.store.writes;
    let valid = brew::default_profile();

    let mut empty_name = valid.clone();
    empty_name.name.clear();
    let mut high_exit = valid.clone();
    high_exit.phases[0].exits[0].value = 11.0;
    let mut no_weight = valid.clone();
    for phase in &mut no_weight.phases {
        phase
            .exits
            .retain(|e| !matches!(e.measure, brew::Measure::Weight | brew::Measure::Ratio));
    }
    for (body, field) in [
        (body_of(&empty_name), "name"),
        (body_of(&high_exit), "phases[0].exits[0].value"),
        (body_of(&no_weight), "phases"),
        (
            body_of(&valid).replace("\"format\":1", "\"format\":2"),
            "format",
        ),
        (r#"{"format":1}"#.to_string(), "profile"),
        (body_of(&valid).replace("\"name\"", "\"nom\""), "profile"),
    ] {
        let response = put(&mut rig, body.as_bytes());
        assert_eq!(response.status, "400 Bad Request", "{body}");
        assert_eq!(field_of(&response).as_deref(), Some(field), "{body}");
        assert_eq!(*rig.core.config(), before);
        assert_eq!(rig.core.store.writes, writes);
    }
    for body in ["", "not json", &" ".repeat(MAX_BODY + 1)] {
        let response = put(&mut rig, body.as_bytes());
        assert_eq!(response.status, "400 Bad Request");
        assert_eq!(response.body, r#"{"error":"invalid_json"}"#);
    }
    // Refus d'écriture : rien ne change.
    rig.core.store.fail_writes = true;
    let mut other = valid.clone();
    other.stop_lead_g = 2.0;
    let response = put(&mut rig, body_of(&other).as_bytes());
    assert_eq!(response.status, "500 Internal Server Error");
    assert_eq!(response.body, r#"{"error":"storage","field":"nvs"}"#);
    assert_eq!(*rig.core.config(), before);
}

#[test]
fn a_full_profile_fits_in_the_request_body_limit() {
    let mut profile = brew::default_profile();
    let phase = profile.phases[3].clone();
    profile.phases = (0..10)
        .map(|i| {
            let mut p = phase.clone();
            p.name = format!("phase {i} avec un nom long ok");
            p.name.truncate(24);
            p.kind = if i < 3 {
                brew::Kind::Filling
            } else {
                brew::Kind::Brew
            };
            p.exits = (0..4)
                .map(|j| brew::Exit {
                    measure: if j == 0 {
                        brew::Measure::Weight
                    } else {
                        brew::Measure::Pressure
                    },
                    op: brew::Op::Gte,
                    value: 1.0 + j as f32 + i as f32 / 10.0,
                })
                .collect();
            p.transition = Some(brew::Transition {
                curve: brew::Curve::EaseInOut,
                over: brew::Over::Time,
                length: 2.5,
                from_measured: false,
            });
            p
        })
        .collect();
    profile.validate().unwrap();
    let body = body_of(&profile);
    assert!(body.len() <= MAX_BODY, "{}", body.len());
    let mut rig = Rig::new();
    assert_eq!(put(&mut rig, body.as_bytes()).status, "200 OK");
}

#[test]
fn put_profile_is_refused_during_a_cycle() {
    let mut rig = prepared_rig();
    assert_eq!(
        act(&mut rig, Action::StartBrew, ActionSource::Ui),
        ActionStatus::Ok
    );
    let before = rig.core.config().clone();
    let writes = rig.core.store.writes;
    let mut other = brew::default_profile();
    other.stop_lead_g = 2.0;
    let response = put(&mut rig, body_of(&other).as_bytes());
    assert_eq!(response.status, "409 Conflict");
    assert_eq!(response.body, r#"{"error":"busy","field":"cycle"}"#);
    assert_eq!(*rig.core.config(), before);
    assert_eq!(rig.core.store.writes, writes);
    // La lecture reste permise.
    assert_eq!(handle_get_profile(&rig.core).status, "200 OK");
}

// --- Actions du poids cible et de l'anticipation --------------------------------

#[test]
fn set_target_weight_rewrites_and_persists_the_profile() {
    let mut rig = Rig::new();
    let before = rig.core.config().revision;
    assert_eq!(
        act(&mut rig, Action::SetTargetWeight(30.5), ActionSource::Ui),
        ActionStatus::Ok
    );
    let c = rig.core.config();
    assert_eq!(c.profile.target_weight_g(), Some(30.5));
    assert_eq!(c.revision, before + 1);
    let mut store = rig.core.store.clone();
    assert_eq!(
        ConfigManager::init(&mut store)
            .0
            .get()
            .profile
            .target_weight_g(),
        Some(30.5)
    );
    // Bornes et pas.
    for grams in [9.5, 100.5, 20.2, f32::NAN] {
        assert_eq!(
            act(&mut rig, Action::SetTargetWeight(grams), ActionSource::Ui),
            ActionStatus::InvalidValue,
            "{grams}"
        );
    }
    assert_eq!(rig.core.config().profile.target_weight_g(), Some(30.5));
}

#[test]
fn set_stop_lead_rewrites_and_persists_the_profile() {
    let mut rig = Rig::new();
    assert_eq!(
        act(&mut rig, Action::SetStopLead(2.5), ActionSource::Ui),
        ActionStatus::Ok
    );
    assert_eq!(rig.core.config().profile.stop_lead_g, 2.5);
    for grams in [-0.5, 20.5, 1.2] {
        assert_eq!(
            act(&mut rig, Action::SetStopLead(grams), ActionSource::Ui),
            ActionStatus::InvalidValue,
            "{grams}"
        );
    }
    assert_eq!(rig.core.config().profile.stop_lead_g, 2.5);
}

#[test]
fn the_profile_actions_are_for_the_ui_and_refused_during_a_cycle() {
    let mut rig = prepared_rig();
    let before = rig.core.config().clone();
    assert_eq!(
        act(&mut rig, Action::SetTargetWeight(30.0), ActionSource::Http),
        ActionStatus::Unavailable
    );
    assert_eq!(*rig.core.config(), before);
    assert_eq!(
        act(&mut rig, Action::StartBrew, ActionSource::Ui),
        ActionStatus::Ok
    );
    assert_eq!(
        act(&mut rig, Action::SetTargetWeight(30.0), ActionSource::Ui),
        ActionStatus::CycleActive
    );
    assert_eq!(
        act(&mut rig, Action::SetStopLead(2.0), ActionSource::Ui),
        ActionStatus::CycleActive
    );
    assert_eq!(*rig.core.config(), before);
}

#[test]
fn start_is_refused_without_a_scale() {
    let mut rig = Rig::new();
    rig.ready();
    let clock = rig.clock();
    assert_eq!(
        rig.core.put_config(clock, &Rig::ready_config()).status,
        ConfigStatus::Ok
    );
    rig.advance(4000);
    let clock = rig.clock();
    let result = rig.core.perform_action(
        clock,
        &ActionCommand::new(Action::StartBrew),
        ActionSource::Ui,
    );
    assert_eq!(result.status, ActionStatus::NoScale);
    assert_eq!(result.reason, "no_scale");
    assert!(!rig.core.snapshot(clock).cycle_state.is_active());
    rig.attach_scale(0.0);
    assert_eq!(
        act(&mut rig, Action::StartBrew, ActionSource::Ui),
        ActionStatus::Ok
    );
}

// --- Capture HF ------------------------------------------------------------------------

fn header_of(rig: &Rig) -> Json {
    let response = hf_capture_document(&rig.core, None);
    assert_eq!(response.status, "200 OK");
    json::parse(response.body.as_bytes()).expect("document JSON valide")
}

fn run_brew(rig: &mut Rig) {
    let clock = rig.clock();
    let started = rig.core.perform_action(
        clock,
        &ActionCommand::new(Action::StartBrew),
        ActionSource::Ui,
    );
    assert_eq!(started.reason, "ok");
    rig.collect();
    rig.advance(3000);
    // Le café tombe : la tasse atteint le poids cible.
    rig.scale_weight_g = Some(25.0);
    rig.advance(15_000);
}

#[test]
fn hf_capture_v4_header_carries_firmware_and_the_starting_profile() {
    let mut rig = prepared_rig();
    let mut profile = brew::default_profile();
    profile.name = "lungo".into();
    profile.basket = "IMS 58 mm".into();
    profile.dose_g = Some(14.5);
    let clock = rig.clock();
    assert_eq!(
        rig.core.put_profile(clock, &profile).status,
        ConfigStatus::Ok
    );
    run_brew(&mut rig);

    let root = header_of(&rig);
    assert_eq!(
        root.get("schema").and_then(Json::as_str),
        Some("coffeeflow.hf_capture.v4")
    );
    let firmware = root.get("firmware").expect("firmware");
    let screen = format!(
        "{}.{}.{}",
        FIRMWARE_VERSION.major, FIRMWARE_VERSION.minor, FIRMWARE_VERSION.patch
    );
    assert_eq!(
        firmware.get("screen").and_then(Json::as_str),
        Some(screen.as_str())
    );
    assert_eq!(
        firmware.get("sensors").and_then(Json::as_str),
        Some("0.4.0")
    );
    // Chaque échantillon porte la consigne de pression et la régulation.
    let Some(Json::Array(samples)) = root.get("samples") else {
        panic!("samples");
    };
    assert!(!samples.is_empty());
    assert!(samples.iter().all(|s| {
        s.get("pressure_setpoint_bar")
            .and_then(Json::as_f64)
            .is_some()
            && matches!(
                s.get("regulation").and_then(Json::as_str),
                Some(
                    "off"
                        | "pressure"
                        | "pressure_limit"
                        | "pump_flow"
                        | "pump_flow_limit"
                        | "cup_flow"
                )
            )
    }));
    assert!(
        samples
            .iter()
            .any(|s| s.get("regulation").and_then(Json::as_str) != Some("off"))
    );
    // Chaque échantillon porte l'indice de phase (null hors phases) et la
    // consigne de débit (null sans).
    assert!(samples.iter().all(|s| {
        s.get("phase_index").is_some()
            && s.get("flow_setpoint_ml_s").is_some()
            && s.get("mode").and_then(Json::as_str).is_some()
    }));
    let phases: Vec<usize> = samples
        .iter()
        .filter_map(|s| s.get("phase_index").and_then(Json::as_f64))
        .map(|i| i as usize)
        .collect();
    assert_eq!(phases.first(), Some(&0));
    assert!(phases.windows(2).all(|w| w[0] <= w[1]));
    assert!(phases.iter().all(|&i| i < 4));
    // Le remplissage de la phase 0 se règle en débit : sa consigne est celle
    // du profil.
    let filling = samples
        .iter()
        .find(|s| s.get("phase_index").and_then(Json::as_f64) == Some(0.0))
        .unwrap();
    assert_eq!(filling.get("mode").and_then(Json::as_str), Some("filling"));
    assert_eq!(
        filling.get("flow_setpoint_ml_s").and_then(Json::as_f64),
        Some(4.5)
    );
    // Les dernières gouttes sont hors phases.
    let last = samples.last().unwrap();
    assert_eq!(last.get("mode").and_then(Json::as_str), Some("cooldown"));
    assert_eq!(last.get("phase_index"), Some(&Json::Null));
    // Le profil est celui du départ, dans le format de `/profile`.
    let captured = root.get("profile").expect("profile");
    assert_eq!(captured.get("name").and_then(Json::as_str), Some("lungo"));
    assert_eq!(captured.get("dose_g").and_then(Json::as_f64), Some(14.5));
    let served = json::parse(handle_get_profile(&rig.core).body.as_bytes()).unwrap();
    assert_eq!(captured, &served);
    // Clés dans l'ordre : firmware, profile, session.
    let text = hf_capture_document(&rig.core, None).body;
    let at = |key: &str| text.find(&format!("\"{key}\":")).unwrap();
    assert!(at("dropped_samples") < at("firmware"));
    assert!(at("firmware") < at("profile"));
    assert!(at("profile") < at("session"));
    assert!(at("session") < at("samples"));

    // Un changement de profil après l'infusion ne réécrit pas la capture.
    let clock = rig.clock();
    assert_eq!(
        rig.core.put_profile(clock, &brew::default_profile()).status,
        ConfigStatus::Ok
    );
    assert_eq!(
        header_of(&rig)
            .get("profile")
            .and_then(|p| p.get("name"))
            .and_then(Json::as_str),
        Some("lungo")
    );
}

#[test]
fn hf_capture_other_origins_carry_firmware_without_profile() {
    let mut rig = Rig::new();
    rig.ready();
    let clock = rig.clock();
    rig.core.perform_action(
        clock,
        &ActionCommand::new(Action::PurgePress),
        ActionSource::Ui,
    );
    rig.advance(500);
    let clock = rig.clock();
    rig.core.perform_action(
        clock,
        &ActionCommand::new(Action::PurgeRelease),
        ActionSource::Ui,
    );
    rig.advance(6000);
    let root = header_of(&rig);
    assert_eq!(root.get("origin").and_then(Json::as_str), Some("purge"));
    assert!(root.get("firmware").is_some());
    assert!(root.get("profile").is_none());
    assert!(root.get("session").is_none());
}

#[test]
fn unknown_sensors_version_is_null() {
    let info = hf_capture::Info::default();
    let context = hf_capture::Context {
        screen_version: (0, 4, 22),
        sensors_version: None,
        enclosure: None,
        profile: None,
    };
    let header = hf_capture::export_header(&info, View::Both, None, &context);
    assert!(
        header.contains(
            r#""firmware":{"screen":"0.4.22","sensors":null},"enclosure":null,"samples":["#
        )
    );
}

fn purge(rig: &mut Rig) {
    let clock = rig.clock();
    rig.core.perform_action(
        clock,
        &ActionCommand::new(Action::PurgePress),
        ActionSource::Ui,
    );
    rig.advance(500);
    let clock = rig.clock();
    rig.core.perform_action(
        clock,
        &ActionCommand::new(Action::PurgeRelease),
        ActionSource::Ui,
    );
    rig.advance(6000);
}

#[test]
fn hf_capture_header_carries_the_enclosure_reading_at_start() {
    let mut rig = Rig::new();
    rig.ready();
    // Codes du banc : 24,56 °C et 42,9 %.
    let clock = rig.clock();
    rig.core.on_enclosure_reading(clock, 26_051, 25_638, true);
    purge(&mut rig);
    let text = hf_capture_document(&rig.core, None).body;
    assert!(text.contains(r#""enclosure":{"temperature_c":24.56,"humidity_pct":42.9},"#));
    let at = |key: &str| text.find(&format!("\"{key}\":")).unwrap();
    assert!(at("firmware") < at("enclosure"));
    assert!(at("enclosure") < at("samples"));

    // Une lecture ultérieure ne réécrit pas la capture.
    let clock = rig.clock();
    rig.core.on_enclosure_reading(clock, 30_000, 30_000, true);
    let root = header_of(&rig);
    let enclosure = root.get("enclosure").expect("enclosure");
    assert_eq!(
        enclosure.get("temperature_c").and_then(Json::as_f64),
        Some(24.56)
    );
}

#[test]
fn hf_capture_enclosure_is_null_without_a_fresh_reading() {
    let mut rig = Rig::new();
    rig.ready();
    purge(&mut rig);
    assert_eq!(header_of(&rig).get("enclosure"), Some(&Json::Null));

    // Une lecture vieille de plus de deux périodes ne compte plus.
    let clock = rig.clock();
    rig.core.on_enclosure_reading(clock, 26_051, 25_638, true);
    rig.advance(2500);
    purge(&mut rig);
    assert_eq!(header_of(&rig).get("enclosure"), Some(&Json::Null));

    // Une lecture en erreur non plus.
    let clock = rig.clock();
    rig.core.on_enclosure_reading(clock, 26_051, 25_638, false);
    purge(&mut rig);
    assert_eq!(header_of(&rig).get("enclosure"), Some(&Json::Null));
}

#[test]
fn hf_capture_samples_carry_the_cell_conversions_since_the_previous_one() {
    use protocol::Message;
    use protocol::messages::StatusScalePayload;
    let mut rig = Rig::new();
    rig.ready();
    let mut sequence = 0u16;
    // Deux conversions par pas de 50 ms, à 1 000 et 1 100 comptes.
    let mut run = |rig: &mut Rig, ms: i64| {
        for _ in 0..ms / 50 {
            for raw in [1000, 1100] {
                sequence = sequence.wrapping_add(1);
                rig.rx(Message::StatusScale(StatusScalePayload {
                    raw,
                    sequence,
                    flags: StatusScalePayload::FLAG_VALID,
                }));
            }
            rig.advance(50);
        }
    };
    run(&mut rig, 1000);
    let clock = rig.clock();
    rig.core.perform_action(
        clock,
        &ActionCommand::new(Action::PurgePress),
        ActionSource::Ui,
    );
    run(&mut rig, 1000);
    let clock = rig.clock();
    rig.core.perform_action(
        clock,
        &ActionCommand::new(Action::PurgeRelease),
        ActionSource::Ui,
    );
    run(&mut rig, 6000);
    let root = header_of(&rig);
    let Some(Json::Array(samples)) = root.get("samples") else {
        panic!("samples");
    };
    assert!(samples.len() > 20, "{}", samples.len());
    let counts_per_g = f64::from(screen_core::scale_cell::DEFAULT_COUNTS_PER_G);
    let full: Vec<&Json> = samples
        .iter()
        .skip(1)
        .filter(|s| s.get("weight_conversions").and_then(Json::as_f64) == Some(4.0))
        .collect();
    assert!(
        full.len() + 3 >= samples.len(),
        "{} sur {}",
        full.len(),
        samples.len()
    );
    for s in full {
        let mean = s.get("weight_mean_g").and_then(Json::as_f64).unwrap();
        let std = s.get("weight_std_g").and_then(Json::as_f64).unwrap();
        assert!((mean - 1050.0 / counts_per_g).abs() < 1e-4, "{mean}");
        assert!((std - 50.0 / counts_per_g).abs() < 1e-4, "{std}");
    }
}

#[test]
fn hf_capture_sample_exports_the_cell_statistics() {
    use screen_core::hf_capture::{self, Sample, View};
    let sample = Sample {
        weight_g: 1.25,
        weight_mean_g: 1.2,
        weight_std_g: 0.04,
        weight_conversions: 4,
        ..Sample::default()
    };
    for view in [View::Calibrated, View::Both] {
        let text = hf_capture::export_sample(&sample, view, true);
        let parsed = json::parse(text.as_bytes()).expect("échantillon JSON valide");
        assert_eq!(
            parsed.get("weight_mean_g").and_then(Json::as_f64),
            Some(1.2)
        );
        assert_eq!(
            parsed.get("weight_std_g").and_then(Json::as_f64),
            Some(0.04)
        );
        assert_eq!(
            parsed.get("weight_conversions").and_then(Json::as_f64),
            Some(4.0)
        );
        let none = hf_capture::export_sample(&Sample::default(), view, true);
        let parsed = json::parse(none.as_bytes()).expect("échantillon JSON valide");
        assert_eq!(parsed.get("weight_mean_g"), Some(&Json::Null));
        assert_eq!(parsed.get("weight_std_g"), Some(&Json::Null));
    }
}

#[test]
fn hf_capture_sample_exports_the_regulation_and_the_cup_flow() {
    use screen_core::hf_capture::{self, Sample, View};
    use screen_core::machine::Regulation;
    let sample = Sample {
        regulation: Regulation::PressureLimit,
        cup_flow_centi_g_s: hf_capture::cup_flow_centi_g_s(Some(1.384)),
        ..Sample::default()
    };
    for view in [View::Raw, View::Calibrated, View::Both] {
        let text = hf_capture::export_sample(&sample, view, true);
        let parsed = json::parse(text.as_bytes()).expect("échantillon JSON valide");
        assert_eq!(
            parsed.get("regulation").and_then(Json::as_str),
            Some("pressure_limit")
        );
        assert_eq!(
            parsed.get("cup_flow_g_s").and_then(Json::as_f64),
            Some(1.38)
        );
    }
    assert_eq!(
        hf_capture::cup_flow_centi_g_s(None),
        hf_capture::CUP_FLOW_ABSENT
    );
}

/// Joue le profil par défaut avec une pression qui suit la phase en cours :
/// 1 bar au remplissage, 2,7 bar en pré-infusion, montée à 9 bar, puis
/// 1,5 g/s en tasse pendant l'infusion.
fn play_default_profile(rig: &mut Rig) {
    assert_eq!(
        act(rig, Action::StartBrew, ActionSource::Ui),
        ActionStatus::Ok
    );
    let mut in_brew_s = 0.0f32;
    for _ in 0..600 {
        let phase = rig.snapshot().phase_index;
        match phase {
            Some(0) => rig.pressure_bar = 1.2,
            Some(1) => rig.pressure_bar = 2.7,
            Some(2) => rig.pressure_bar = (rig.pressure_bar + 0.4).min(9.0),
            Some(3) => {
                rig.pressure_bar = 9.0;
                in_brew_s += 0.1;
                rig.scale_weight_g = Some(1.5 * in_brew_s);
            }
            _ => {}
        }
        rig.advance(100);
        if rig.snapshot().cycle_state == screen_core::snapshot::CycleState::Finished {
            break;
        }
    }
    rig.advance(15_000);
}

#[test]
fn the_shot_summary_of_the_default_profile_matches_the_pressure_definition() {
    let mut rig = prepared_rig();
    play_default_profile(&mut rig);
    let s = rig.snapshot().shot;
    let samples = rig.core.hf_capture_samples();
    use hf_capture::SampleMode::{Infusion, Ramp};
    let infusing = |m| m == Ramp || m == Infusion;
    // Ancienne définition : de 8 bar (consigne − 1) à l'arrêt de la pompe,
    // plateau 2 s plus tard au dernier échantillon d'infusion.
    let t_of = |i: usize| samples[i].t_ms as f32 / 1000.0;
    let reached = samples
        .iter()
        .position(|x| infusing(x.mode) && x.pressure_bar >= 8.0)
        .expect("8 bar atteints");
    let old_infusion_s = s.pump_stop_s - t_of(reached);
    // Le moteur confirme la pression sur deux mesures : la phase `brew`
    // commence un à deux échantillons après le premier à 8 bar.
    assert!(
        (s.infusion_s - old_infusion_s).abs() < 0.3,
        "{} contre {}",
        s.infusion_s,
        old_infusion_s
    );
    let brew_start = samples.iter().position(|x| x.mode == Infusion).unwrap();
    assert!((t_of(brew_start) - t_of(reached)).abs() < 0.3);
    let first = samples
        .iter()
        .enumerate()
        .find(|(i, x)| infusing(x.mode) && t_of(*i) >= t_of(reached) + 2.0)
        .unwrap()
        .0;
    let last = samples.iter().rposition(|x| infusing(x.mode)).unwrap();
    let pressure = samples[first..=last]
        .iter()
        .filter(|x| infusing(x.mode))
        .map(|x| x.pressure_bar)
        .sum::<f32>()
        / samples[first..=last]
            .iter()
            .filter(|x| infusing(x.mode))
            .count() as f32;
    let rate = (samples[last].weight_g - samples[first].weight_g) / (t_of(last) - t_of(first));
    assert!(s.resistance_bar_s_g.is_finite() && s.plateau_pressure_bar.is_finite());
    assert!(
        (s.plateau_pressure_bar - pressure).abs() < 0.2,
        "{} contre {pressure}",
        s.plateau_pressure_bar
    );
    assert!(
        (s.resistance_bar_s_g - pressure / rate).abs() < 0.5,
        "{} contre {}",
        s.resistance_bar_s_g,
        pressure / rate
    );
}
