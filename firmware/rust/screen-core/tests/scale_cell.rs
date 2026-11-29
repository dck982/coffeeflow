//! Balance à cellule de charge : priorité de source, tare, calibration.

mod common;

use common::{Rig, from_sensors};
use protocol::Message;
use protocol::messages::StatusScalePayload;
use screen_core::config::MemoryConfigStore;
use screen_core::core::{
    Action, ActionCommand, ActionSource, ActionStatus, BleCommand, Clock, Core, Output,
};
use screen_core::scale_cell::{
    CALIBRATION_SAMPLES, Calibration, CalibrationNote, DEFAULT_COUNTS_PER_G, ScaleSource,
    TARE_SAMPLES,
};

struct Bench {
    rig: Rig,
    sequence: u16,
}

impl Bench {
    fn new() -> Self {
        let mut rig = Rig::new();
        rig.ready();
        rig.take_outputs();
        Self { rig, sequence: 0 }
    }

    /// `n` conversions espacées de 25 ms, avec le pas du cœur.
    fn feed_flags(&mut self, n: u32, raw: i32, flags: u8) {
        for _ in 0..n {
            self.rig.now_us += 25_000;
            self.sequence = self.sequence.wrapping_add(1);
            let clock = self.rig.clock();
            let frame = from_sensors(Message::StatusScale(StatusScalePayload {
                raw,
                sequence: self.sequence,
                flags,
            }));
            self.rig.core.on_can_frame(clock, &frame);
            self.rig.core.tick(clock);
        }
    }

    fn feed(&mut self, n: u32, raw: i32) {
        self.feed_flags(n, raw, StatusScalePayload::FLAG_VALID);
    }

    /// Le temps passe sans conversion.
    fn silence(&mut self, ms: i64) {
        for _ in 0..ms / 50 {
            self.rig.now_us += 50_000;
            let clock = self.rig.clock();
            self.rig.core.tick(clock);
        }
    }

    fn act(&mut self, action: Action) -> ActionStatus {
        let clock = self.rig.clock();
        self.rig
            .core
            .perform_action(clock, &ActionCommand::new(action), ActionSource::Ui)
            .status
    }

    fn acaia(&mut self, weight_g: f32) {
        let clock = self.rig.clock();
        self.rig.core.update_scale_connection(clock, true);
        self.rig.core.update_scale_weight(clock, weight_g);
    }

    fn snapshot(&mut self) -> screen_core::snapshot::Snapshot {
        self.rig.snapshot()
    }
}

#[test]
fn the_cell_beats_acaia_which_beats_nothing() {
    let mut b = Bench::new();
    assert_eq!(b.snapshot().scale_source, ScaleSource::None);
    assert!(!b.snapshot().scale_present);

    b.acaia(55.0);
    let s = b.snapshot();
    assert_eq!(s.scale_source, ScaleSource::Acaia);
    assert!(s.scale_present);
    assert_eq!(s.weight_g, 55.0);

    // 1850,5 comptes par gramme : 2 g avec le zéro de la NVS (0).
    b.feed(1, 3701);
    let s = b.snapshot();
    assert_eq!(s.scale_source, ScaleSource::Cell);
    assert!(s.scale_present);
    assert!((s.weight_g - 2.0).abs() < 1e-3);
    assert_eq!(s.scale_raw, 3701);
}

#[test]
fn acaia_weights_are_ignored_while_the_cell_is_the_source() {
    let mut b = Bench::new();
    b.feed(4, 18505);
    b.acaia(99.0);
    let s = b.snapshot();
    assert_eq!(s.scale_source, ScaleSource::Cell);
    assert!((s.weight_g - 10.0).abs() < 1e-3);
    b.feed(1, 18505);
    b.acaia(77.0);
    assert!((b.snapshot().weight_g - 10.0).abs() < 1e-3);
}

#[test]
fn falling_back_to_acaia_when_the_cell_disappears() {
    let mut b = Bench::new();
    b.feed(4, 18505);
    assert_eq!(b.snapshot().scale_source, ScaleSource::Cell);
    // Les conversions s'arrêtent ; l'Acaia, connectée, continue de peser.
    for _ in 0..50 {
        b.silence(50);
        b.acaia(42.0);
    }
    let s = b.snapshot();
    assert_eq!(s.scale_source, ScaleSource::Acaia);
    assert_eq!(s.weight_g, 42.0);
    // Puis l'Acaia se tait aussi.
    b.silence(2500);
    let s = b.snapshot();
    assert_eq!(s.scale_source, ScaleSource::None);
    assert!(!s.scale_present);
}

#[test]
fn frames_without_the_valid_flag_do_not_announce_the_cell() {
    let mut b = Bench::new();
    b.feed_flags(3, 0, 0);
    assert_eq!(b.snapshot().scale_source, ScaleSource::None);
}

#[test]
fn tare_on_the_cell_averages_twenty_conversions_without_ble_or_nvs() {
    let mut b = Bench::new();
    b.feed(4, 50_000);
    assert_eq!(b.act(Action::Tare), ActionStatus::Ok);
    let outputs = b.rig.take_outputs();
    assert!(!outputs.iter().any(|o| matches!(o, Output::Ble(_))));
    b.feed(TARE_SAMPLES - 1, 50_000);
    assert!(b.snapshot().scale_zero_raw == 0);
    b.feed(1, 50_000);
    let s = b.snapshot();
    assert_eq!(s.scale_zero_raw, 50_000);
    assert!(s.weight_g.abs() < 1e-3);
    assert!(b.rig.core.store.scale.is_none(), "la tare ne s'écrit pas");
    // Le poids affiché est la moyenne des quatre dernières conversions.
    b.feed(4, 50_000 + 1850);
    assert!((b.snapshot().weight_g - 1.0).abs() < 1e-2);
}

#[test]
fn tare_with_acaia_still_goes_through_ble() {
    let mut b = Bench::new();
    b.acaia(30.0);
    assert_eq!(b.act(Action::Tare), ActionStatus::Ok);
    let outputs = b.rig.take_outputs();
    assert!(outputs.contains(&Output::Ble(BleCommand::Tare)));
}

#[test]
fn calibration_zero_then_mass_persists() {
    let mut b = Bench::new();
    b.feed(4, 7000);
    assert_eq!(b.act(Action::ScaleCalibrateZero), ActionStatus::Ok);
    assert!(b.snapshot().scale_calibration.measuring);
    b.feed(CALIBRATION_SAMPLES - 1, 7000);
    assert!(b.snapshot().scale_calibration.measuring);
    b.feed(1, 7000);
    let s = b.snapshot();
    assert!(!s.scale_calibration.measuring);
    assert_eq!(s.scale_calibration.note, CalibrationNote::ZeroSaved);
    assert_eq!(s.scale_zero_raw, 7000);
    let saved = Calibration::decode(b.rig.core.store.scale.as_deref());
    assert_eq!(saved.zero_raw, 7000);
    assert_eq!(saved.counts_per_g, DEFAULT_COUNTS_PER_G);

    assert_eq!(b.act(Action::ScaleCalibrateMass), ActionStatus::Ok);
    b.feed(CALIBRATION_SAMPLES, 7000 + 184_970);
    let s = b.snapshot();
    assert_eq!(s.scale_calibration.note, CalibrationNote::Saved);
    assert!((s.scale_counts_per_g - 1849.7).abs() < 1e-2);
    assert!((s.weight_g - 100.0).abs() < 1e-2);
    let saved = Calibration::decode(b.rig.core.store.scale.as_deref());
    assert!((saved.counts_per_g - 1849.7).abs() < 1e-2);

    // Un nouveau démarrage relit la calibration.
    let store = MemoryConfigStore {
        scale: b.rig.core.store.scale.clone(),
        ..MemoryConfigStore::default()
    };
    let mut core = Core::new(store, Clock::new(1_000_000));
    let s = core.snapshot(Clock::new(1_000_000));
    assert_eq!(s.scale_zero_raw, 7000);
    assert!((s.scale_counts_per_g - 1849.7).abs() < 1e-2);
}

#[test]
fn calibration_refuses_a_missing_mass() {
    let mut b = Bench::new();
    b.feed(4, 1000);
    assert_eq!(b.act(Action::ScaleCalibrateMass), ActionStatus::Ok);
    // 9,9 comptes par gramme : moins de 10.
    b.feed(CALIBRATION_SAMPLES, 990);
    let s = b.snapshot();
    assert_eq!(s.scale_calibration.note, CalibrationNote::MassAbsent);
    assert_eq!(s.scale_counts_per_g, DEFAULT_COUNTS_PER_G);
    assert!(b.rig.core.store.scale.is_none());
}

#[test]
fn calibration_is_cancelled_by_an_invalid_conversion() {
    let mut b = Bench::new();
    b.feed(4, 1000);
    assert_eq!(b.act(Action::ScaleCalibrateZero), ActionStatus::Ok);
    b.feed(10, 1000);
    b.feed_flags(1, 0, 0);
    let s = b.snapshot();
    assert!(!s.scale_calibration.measuring);
    assert_eq!(s.scale_calibration.note, CalibrationNote::Invalid);
    assert!(b.rig.core.store.scale.is_none());
}

#[test]
fn calibration_is_cancelled_when_the_cell_disappears() {
    let mut b = Bench::new();
    b.feed(4, 1000);
    assert_eq!(b.act(Action::ScaleCalibrateZero), ActionStatus::Ok);
    b.feed(10, 1000);
    b.silence(2500);
    let s = b.snapshot();
    assert!(!s.scale_calibration.measuring);
    assert_eq!(s.scale_calibration.note, CalibrationNote::Lost);
    assert!(b.rig.core.store.scale.is_none());
}

#[test]
fn calibration_is_refused_without_the_cell_or_during_a_cycle() {
    let mut b = Bench::new();
    assert_eq!(b.act(Action::ScaleCalibrateZero), ActionStatus::Unavailable);
    b.acaia(10.0);
    assert_eq!(b.act(Action::ScaleCalibrateMass), ActionStatus::Unavailable);
    assert_eq!(
        b.snapshot().scale_calibration.note,
        CalibrationNote::NotCell
    );

    b.feed(4, 1000);
    assert_eq!(b.act(Action::PurgePress), ActionStatus::Ok);
    b.rig.take_outputs();
    b.feed(4, 1000);
    assert_eq!(b.act(Action::ScaleCalibrateZero), ActionStatus::CycleActive);
    assert!(!b.snapshot().scale_calibration.measuring);
}

#[test]
fn a_second_measurement_is_refused_while_one_runs() {
    let mut b = Bench::new();
    b.feed(4, 1000);
    assert_eq!(b.act(Action::ScaleCalibrateZero), ActionStatus::Ok);
    assert_eq!(b.act(Action::ScaleCalibrateMass), ActionStatus::Unavailable);
    assert_eq!(b.act(Action::Tare), ActionStatus::Unavailable);
}

#[test]
fn the_displayed_cell_weight_is_the_mean_of_the_last_four_conversions() {
    let mut b = Bench::new();
    let per_g = DEFAULT_COUNTS_PER_G;
    b.feed(4, 0);
    b.feed(2, (2.0 * per_g) as i32);
    let s = b.snapshot();
    assert!((s.weight_g - 1.0).abs() < 1e-3, "{}", s.weight_g);
    b.feed(2, (2.0 * per_g) as i32);
    assert!((b.snapshot().weight_g - 2.0).abs() < 1e-3);
}

#[test]
fn the_core_requests_scale_status_every_25_ms() {
    let mut rig = Rig::new();
    rig.take_outputs();
    let clock = rig.clock();
    rig.core.tick(clock);
    let found = rig.collect().iter().any(|o| {
        let Output::Can(f) = o else { return false };
        matches!(
            Message::decode(f),
            Ok(Message::ReqStatus(r))
                if r.target_type == protocol::MessageType::StatusScale as u8 && r.period_ms == 25
        )
    });
    assert!(found);
}

#[test]
fn nvs_without_calibration_gives_the_defaults() {
    let defaults = Calibration::default();
    assert_eq!(defaults.zero_raw, 0);
    assert_eq!(defaults.counts_per_g, 1850.5);
    assert_eq!(Calibration::decode(None), defaults);
    // Mauvaise taille, comptes sous le minimum ou non finis.
    assert_eq!(Calibration::decode(Some(&[1, 2, 3])), defaults);
    let low = Calibration {
        zero_raw: 5,
        counts_per_g: 9.0,
    };
    assert_eq!(Calibration::decode(Some(&low.encode())), defaults);
    let nan = Calibration {
        zero_raw: 5,
        counts_per_g: f32::NAN,
    };
    assert_eq!(Calibration::decode(Some(&nan.encode())), defaults);
    // Une NVS d'avant la calibration (configuration seule) démarre aux défauts.
    let mut core = Core::new(MemoryConfigStore::default(), Clock::new(1_000_000));
    let s = core.snapshot(Clock::new(1_000_000));
    assert_eq!(s.scale_zero_raw, 0);
    assert_eq!(s.scale_counts_per_g, 1850.5);
}

mod smoothing {
    use screen_core::scale_cell::{Calibration, CellScale, DROP_WINDOW};

    /// 1 000 comptes par gramme, zéro à 0 : un brut de 100 vaut 0,1 g.
    fn cell() -> CellScale {
        CellScale::new(Calibration {
            zero_raw: 0,
            counts_per_g: 1000.0,
        })
    }

    fn feed(cell: &mut CellScale, sequence: &mut u16, raw: i32) {
        *sequence = sequence.wrapping_add(1);
        cell.on_sample(raw, *sequence, true, false);
    }

    #[test]
    fn the_drop_weight_averages_the_last_ten_conversions() {
        let mut c = cell();
        let mut seq = 0;
        assert_eq!(c.drop_weight_g(), None);
        feed(&mut c, &mut seq, 100);
        assert!((c.drop_weight_g().unwrap() - 0.1).abs() < 1e-6);
        // ±0,1 g en alternance : la moyenne reste au milieu.
        for k in 0..DROP_WINDOW {
            feed(&mut c, &mut seq, if k % 2 == 0 { 100 } else { -100 });
        }
        assert!(c.drop_weight_g().unwrap().abs() < 1e-6);
        assert!((c.weight_g() + 0.1).abs() < 1e-6);
        // La plus ancienne sort de la fenêtre.
        for _ in 0..DROP_WINDOW {
            feed(&mut c, &mut seq, 300);
        }
        assert!((c.drop_weight_g().unwrap() - 0.3).abs() < 1e-6);
    }

    #[test]
    fn the_weight_averages_the_last_four_conversions() {
        use screen_core::scale_cell::WEIGHT_WINDOW;
        let mut c = cell();
        let mut seq = 0;
        // Sans conversion, la dernière lue (0) tient lieu de poids.
        assert_eq!(c.smoothed_weight_g(), 0.0);
        feed(&mut c, &mut seq, 400);
        assert!((c.smoothed_weight_g() - 0.4).abs() < 1e-6);
        for raw in [900, 100, 300, 500, 100, 300] {
            feed(&mut c, &mut seq, raw);
        }
        assert_eq!(WEIGHT_WINDOW, 4);
        // 300, 500, 100, 300 : 0,3 g ; la fenêtre de goutte garde les sept.
        assert!((c.smoothed_weight_g() - 0.3).abs() < 1e-6);
        assert!((c.drop_weight_g().unwrap() - 2600.0 / 7.0 / 1000.0).abs() < 1e-6);
        // Au-delà d'un tour de la fenêtre de goutte, les quatre dernières.
        for raw in [0, 0, 0, 0, 0, 200, 200, 600, 600] {
            feed(&mut c, &mut seq, raw);
        }
        assert!((c.smoothed_weight_g() - 0.4).abs() < 1e-6);
        // 300, cinq 0, 200, 200, 600, 600 : 1,9 g sur dix.
        assert!((c.drop_weight_g().unwrap() - 0.19).abs() < 1e-6);
    }

    #[test]
    fn an_invalid_or_saturated_conversion_empties_the_window() {
        let mut c = cell();
        let mut seq = 0;
        for _ in 0..DROP_WINDOW {
            feed(&mut c, &mut seq, 500);
        }
        seq += 1;
        c.on_sample(0, seq, false, false);
        assert_eq!(c.drop_weight_g(), None);
        feed(&mut c, &mut seq, 200);
        assert!((c.drop_weight_g().unwrap() - 0.2).abs() < 1e-6);
        seq += 1;
        c.on_sample(i32::MAX >> 8, seq, true, true);
        assert_eq!(c.drop_weight_g(), None);
    }

    #[test]
    fn a_repeated_frame_counts_once() {
        let mut c = cell();
        c.on_sample(100, 7, true, false);
        c.on_sample(900, 7, true, false);
        assert!((c.drop_weight_g().unwrap() - 0.1).abs() < 1e-6);
        assert_eq!(c.take_interval().unwrap().conversions, 1);
    }

    #[test]
    fn the_drop_weight_follows_the_tare() {
        let mut c = cell();
        let mut seq = 0;
        for _ in 0..DROP_WINDOW {
            feed(&mut c, &mut seq, 2000);
        }
        assert!(c.begin(screen_core::scale_cell::Job::Tare));
        for _ in 0..screen_core::scale_cell::TARE_SAMPLES {
            feed(&mut c, &mut seq, 2000);
        }
        assert!(c.drop_weight_g().unwrap().abs() < 1e-6);
    }

    #[test]
    fn the_interval_gives_mean_deviation_and_count_then_restarts() {
        let mut c = cell();
        let mut seq = 0;
        assert_eq!(c.take_interval(), None);
        for raw in [100, 300, 100, 300] {
            feed(&mut c, &mut seq, raw);
        }
        let s = c.take_interval().unwrap();
        assert_eq!(s.conversions, 4);
        assert!((s.mean_g - 0.2).abs() < 1e-6);
        assert!((s.std_g - 0.1).abs() < 1e-6);
        assert_eq!(c.take_interval(), None);
        // Les conversions invalides ne comptent pas.
        seq += 1;
        c.on_sample(0, seq, false, false);
        feed(&mut c, &mut seq, -50);
        let s = c.take_interval().unwrap();
        assert_eq!(s.conversions, 1);
        assert!((s.mean_g + 0.05).abs() < 1e-6);
        assert_eq!(s.std_g, 0.0);
    }

    #[test]
    fn an_unread_interval_stays_bounded() {
        let mut c = cell();
        let mut seq = 0;
        for _ in 0..10_000 {
            feed(&mut c, &mut seq, 8_000_000);
        }
        let s = c.take_interval().unwrap();
        assert!(s.conversions <= 4096);
        assert!((s.mean_g - 8000.0).abs() < 1e-3);
        assert_eq!(s.std_g, 0.0);
    }
}
