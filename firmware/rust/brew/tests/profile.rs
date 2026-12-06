use brew::profile::{self, Range};
use brew::{
    Control, Exit, Kind, Level, Measure, Op, Profile, Pump, Reason, ValidationError,
    default_profile,
};

fn fail(p: &Profile) -> ValidationError {
    p.validate().expect_err("devrait être refusé")
}

#[test]
fn default_is_valid() {
    let p = default_profile();
    assert_eq!(p.validate(), Ok(()));
    assert_eq!(p.phases.len(), 4);
    assert_eq!(p.target_weight_g(), Some(20.0));
    assert_eq!(p.phases[0].pump.pressure_bar, None);
    assert_eq!(p.phases[0].pump.flow_ml_s, Some(Level::Value(4.5)));
    assert_eq!(p.phases[3].kind, Kind::Brew);
}

/// Essaie `value` sur un champ : juste dedans passe, juste dehors est refusé.
fn bound(range: Range, set: impl Fn(&mut Profile, f32), field: &str) {
    let ok = |v: f32| {
        let mut p = default_profile();
        set(&mut p, v);
        p.validate()
    };
    assert_eq!(ok(range.min), Ok(()), "{field} min");
    assert_eq!(ok(range.max), Ok(()), "{field} max");
    let below = ok(range.min - range.step).unwrap_err();
    assert_eq!(below.reason, Reason::OutOfRange, "{field} sous le min");
    let above = ok(range.max + range.step).unwrap_err();
    assert_eq!(above.reason, Reason::OutOfRange, "{field} au-dessus du max");
}

#[test]
fn profile_bounds() {
    bound(profile::DOSE_G, |p, v| p.dose_g = Some(v), "dose_g");
    bound(
        profile::TEMPERATURE_C,
        |p, v| p.temperature_c = v,
        "temperature_c",
    );
    bound(
        profile::STOP_LEAD_G,
        |p, v| p.stop_lead_g = v,
        "stop_lead_g",
    );
    bound(
        profile::DURATION_S,
        |p, v| p.phases[0].duration_s = v,
        "duration_s",
    );
    bound(
        profile::TRANSITION_LENGTH,
        |p, v| p.phases[2].transition.as_mut().unwrap().length = v,
        "transition.length",
    );
    // Consigne de pression (phase 4) et limite de pression (phase 3).
    bound(
        profile::PRESSURE_BAR,
        |p, v| p.phases[3].pump.pressure_bar = Some(Level::Value(v)),
        "pressure_bar consigne",
    );
    bound(
        profile::PRESSURE_BAR,
        |p, v| p.phases[2].pump.pressure_bar = Some(Level::Value(v)),
        "pressure_bar limite",
    );
    bound(
        profile::FLOW_ML_S,
        |p, v| p.phases[0].pump.flow_ml_s = Some(Level::Value(v)),
        "flow_ml_s consigne",
    );
    bound(
        profile::FLOW_ML_S,
        |p, v| p.phases[3].pump.flow_ml_s = Some(Level::Value(v)),
        "flow_ml_s limite",
    );
}

#[test]
fn exit_bounds() {
    for (measure, range) in [
        (Measure::Weight, profile::EXIT_WEIGHT_G),
        (Measure::Ratio, profile::EXIT_RATIO),
        (Measure::Pressure, profile::EXIT_PRESSURE_BAR),
        (Measure::Flow, profile::EXIT_FLOW_ML_S),
        (Measure::Pumped, profile::EXIT_PUMPED_ML),
    ] {
        let check = |v: f32| {
            let mut p = default_profile();
            p.phases[3].exits.push(Exit {
                measure,
                op: Op::Gte,
                value: v,
            });
            p.validate()
        };
        assert_eq!(check(range.min), Ok(()), "{measure:?} min");
        assert_eq!(check(range.max), Ok(()), "{measure:?} max");
        let e = check(range.max + range.step).unwrap_err();
        assert!(
            matches!(e.reason, Reason::OutOfRange | Reason::PressureAboveOpv),
            "{measure:?} {e}"
        );
        assert_eq!(
            (e.phase, e.exit, e.field),
            (Some(3), Some(1), "exits.value")
        );
        let e = check(range.min - range.step).unwrap_err();
        assert_eq!(e.reason, Reason::OutOfRange, "{measure:?} sous le min");
    }
}

#[test]
fn pressure_exit_above_opv_is_refused() {
    let mut p = default_profile();
    p.phases[2].exits[0].value = 10.01;
    let e = fail(&p);
    assert_eq!(e.reason, Reason::PressureAboveOpv);
    assert_eq!((e.phase, e.exit), (Some(2), Some(0)));
    p.phases[2].exits[0].value = brew::OPV_LIMIT_BAR;
    assert_eq!(p.validate(), Ok(()));
}

#[test]
fn off_step_values_are_refused() {
    let mut p = default_profile();
    p.phases[0].pump.flow_ml_s = Some(Level::Value(4.505));
    assert_eq!(fail(&p).reason, Reason::OffStep);
    p.phases[0].pump.flow_ml_s = Some(Level::Value(4.50004));
    assert_eq!(p.validate(), Ok(()), "tolérance d'arrondi");
    p = default_profile();
    p.temperature_c = 90.25;
    assert_eq!(fail(&p).reason, Reason::OffStep);
    p.temperature_c = 92.5;
    assert_eq!(p.validate(), Ok(()));
    p.temperature_c = f32::NAN;
    assert_eq!(fail(&p).reason, Reason::NotFinite);
}

#[test]
fn counts() {
    let mut p = default_profile();
    p.phases.clear();
    let e = fail(&p);
    assert_eq!((e.field, e.reason), ("phases", Reason::TooFew));

    let mut p = default_profile();
    while p.phases.len() < 11 {
        p.phases.push(p.phases[3].clone());
    }
    assert_eq!(fail(&p).reason, Reason::TooMany);

    let mut p = default_profile();
    p.phases[3].exits = (0..5)
        .map(|_| Exit {
            measure: Measure::Weight,
            op: Op::Gte,
            value: 20.0,
        })
        .collect();
    let e = fail(&p);
    assert_eq!(
        (e.phase, e.field, e.reason),
        (Some(3), "exits", Reason::TooMany)
    );
}

#[test]
fn kind_never_decreases() {
    let mut p = default_profile();
    p.phases[2].kind = Kind::Preinfusion; // filling, pre, pre, brew : permis
    assert_eq!(p.validate(), Ok(()));
    p.phases[1].kind = Kind::Brew; // filling, brew, pre
    let e = fail(&p);
    assert_eq!(
        (e.phase, e.field, e.reason),
        (Some(2), "kind", Reason::KindDecreasing)
    );
}

#[test]
fn setpoint_by_mode() {
    let mut p = default_profile();
    p.phases[3].pump.pressure_bar = None;
    let e = fail(&p);
    assert_eq!(
        (e.phase, e.field, e.reason),
        (Some(3), "pump.pressure_bar", Reason::SetpointMissing)
    );

    let mut p = default_profile();
    p.phases[0].pump.flow_ml_s = None;
    assert_eq!(fail(&p).field, "pump.flow_ml_s");

    let mut p = default_profile();
    p.phases[1].pump = Pump {
        control: Control::Off,
        pressure_bar: None,
        flow_ml_s: None,
    };
    assert_eq!(p.validate(), Ok(()));
    p.phases[1].pump.flow_ml_s = Some(Level::Value(1.0));
    assert_eq!(fail(&p).reason, Reason::PumpOffWithValue);
}

#[test]
fn weight_exit_and_dose() {
    let mut p = default_profile();
    p.phases[3].exits.clear();
    let e = fail(&p);
    assert_eq!((e.field, e.reason), ("phases", Reason::NoWeightExit));

    // Un ratio compte comme poids, mais exige la dose.
    p.phases[3].exits.push(Exit {
        measure: Measure::Ratio,
        op: Op::Gte,
        value: 2.0,
    });
    assert_eq!(p.validate(), Ok(()));
    assert_eq!(p.target_weight_g(), Some(15.0));
    p.dose_g = None;
    let e = fail(&p);
    assert_eq!(
        (e.phase, e.exit, e.reason),
        (Some(3), Some(0), Reason::RatioNeedsDose)
    );
}

#[test]
fn target_weight_is_the_largest() {
    let mut p = default_profile();
    p.phases[1].exits.push(Exit {
        measure: Measure::Weight,
        op: Op::Gte,
        value: 3.0,
    });
    assert_eq!(p.target_weight_g(), Some(20.0));
    p.phases[2].exits.push(Exit {
        measure: Measure::Ratio,
        op: Op::Gte,
        value: 3.0,
    });
    assert_eq!(p.target_weight_g(), Some(22.5));
    p.phases[2].exits.push(Exit {
        measure: Measure::Weight,
        op: Op::Lte,
        value: 40.0,
    });
    assert_eq!(p.target_weight_g(), Some(40.0));
    p.phases[3].exits.clear();
    p.phases[2].exits.clear();
    p.phases[1].exits.clear();
    assert_eq!(p.target_weight_g(), None);
}

#[test]
fn texts() {
    let check = |f: &dyn Fn(&mut Profile)| {
        let mut p = default_profile();
        f(&mut p);
        p.validate()
    };
    assert_eq!(check(&|p| p.name = "a".repeat(20)), Ok(()));
    assert_eq!(
        check(&|p| p.name = "a".repeat(21)).unwrap_err().reason,
        Reason::TextTooLong
    );
    assert_eq!(
        check(&|p| p.name.clear()).unwrap_err().reason,
        Reason::TextTooShort
    );
    assert_eq!(
        check(&|p| p.name = " x".into()).unwrap_err().reason,
        Reason::TextPadded
    );
    assert_eq!(
        check(&|p| p.name = "x ".into()).unwrap_err().reason,
        Reason::TextPadded
    );
    assert_eq!(
        check(&|p| p.name = "a\u{0}b".into()).unwrap_err().reason,
        Reason::TextControl
    );
    assert_eq!(check(&|p| p.basket = "b".repeat(24)), Ok(()));
    assert_eq!(
        check(&|p| p.basket = "b".repeat(25)).unwrap_err().reason,
        Reason::TextTooLong
    );
    assert_eq!(check(&|p| p.basket.clear()), Ok(()));
    assert_eq!(check(&|p| p.phases[0].name = "p".repeat(24)), Ok(()));
    assert_eq!(
        check(&|p| p.phases[0].name = "p".repeat(25))
            .unwrap_err()
            .reason,
        Reason::TextTooLong
    );
    assert_eq!(
        check(&|p| p.phases[0].name.clear()).unwrap_err().reason,
        Reason::TextTooShort
    );
}

#[test]
fn utf8_texts_must_fit_32_bytes() {
    let check = |f: &dyn Fn(&mut Profile)| {
        let mut p = default_profile();
        f(&mut p);
        p.validate()
    };
    // 16 caractères de 2 octets : 32 octets, accepté ; 17 : refusé.
    assert_eq!(check(&|p| p.name = "é".repeat(16)), Ok(()));
    let e = check(&|p| p.name = "é".repeat(17)).unwrap_err();
    assert_eq!((e.field, e.reason), ("name", Reason::TextTooManyBytes));
    // 8 caractères de 4 octets : 32 octets.
    assert_eq!(check(&|p| p.phases[1].name = "😀".repeat(8)), Ok(()));
    let e = check(&|p| p.phases[1].name = "😀".repeat(9)).unwrap_err();
    assert_eq!((e.phase, e.reason), (Some(1), Reason::TextTooManyBytes));
    assert_eq!(
        check(&|p| p.basket = "日".repeat(11)).unwrap_err().reason,
        Reason::TextTooManyBytes
    );
}

#[test]
fn unknown_format_is_refused() {
    let mut p = default_profile();
    p.format = 2;
    let e = fail(&p);
    assert_eq!((e.field, e.reason), ("format", Reason::UnknownFormat));
}

#[test]
fn error_display_names_the_field() {
    let mut p = default_profile();
    p.phases[2].exits[0].value = 11.0;
    let s = std::format!("{}", fail(&p));
    assert!(
        s.contains("phase 3") && s.contains("condition 1") && s.contains("exits.value"),
        "{s}"
    );
}
