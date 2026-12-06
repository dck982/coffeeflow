use brew::{
    Control, Curve, DecodeError, Exit, Kind, Level, Measure, Op, Over, PROFILE_BLOB_LEN, Phase,
    Profile, Pump, Transition, decode, default_profile, encode,
};

fn roundtrip(p: &Profile) -> Profile {
    decode(&encode(p)).expect("décodage")
}

#[test]
fn blob_size() {
    assert_eq!(PROFILE_BLOB_LEN, 611);
}

#[test]
fn default_roundtrips() {
    let p = default_profile();
    assert_eq!(roundtrip(&p), p);
    assert_eq!(roundtrip(&p).validate(), Ok(()));
}

#[test]
fn hold_and_absent_roundtrip() {
    let mut p = default_profile();
    p.phases[1].pump.pressure_bar = Some(Level::Hold);
    p.phases[1].pump.flow_ml_s = Some(Level::Hold);
    p.phases[0].pump.pressure_bar = None;
    p.phases[3].pump.flow_ml_s = None;
    let q = roundtrip(&p);
    assert_eq!(q, p);
    assert_eq!(q.phases[1].pump.pressure_bar, Some(Level::Hold));
    assert_eq!(q.phases[0].pump.pressure_bar, None);
    assert_eq!(q.validate(), Ok(()));
}

#[test]
fn zero_is_not_absent() {
    let mut p = default_profile();
    p.phases[1].pump.pressure_bar = Some(Level::Value(0.0));
    p.dose_g = None;
    p.phases[3].exits[0].value = 20.0;
    assert_eq!(roundtrip(&p), p);
}

fn full_profile() -> Profile {
    let measures = [
        Measure::Weight,
        Measure::Ratio,
        Measure::Pressure,
        Measure::Flow,
    ];
    let kinds = [
        Kind::Filling,
        Kind::Filling,
        Kind::Preinfusion,
        Kind::Preinfusion,
        Kind::Preinfusion,
        Kind::Ramp,
        Kind::Ramp,
        Kind::Brew,
        Kind::Brew,
        Kind::Brew,
    ];
    let curves = [
        Curve::Linear,
        Curve::EaseIn,
        Curve::EaseOut,
        Curve::EaseInOut,
    ];
    let overs = [Over::Time, Over::Weight, Over::Pumped];
    let controls = [Control::Flow, Control::Pressure];
    let phases = (0..10)
        .map(|i| {
            let control = controls[i % 2];
            let (pressure, flow) = if control == Control::Flow {
                (
                    Some(Level::Value((100 + i * 37) as f32 / 100.0)),
                    Some(Level::Value((200 + i * 11) as f32 / 100.0)),
                )
            } else {
                (
                    Some(Level::Value((900 - i * 7) as f32 / 100.0)),
                    Some(Level::Value(14.99)),
                )
            };
            Phase {
                name: format!("phase numéro {i} é"),
                kind: kinds[i],
                pump: Pump {
                    control,
                    pressure_bar: pressure,
                    flow_ml_s: flow,
                },
                transition: (i % 3 != 0).then(|| Transition {
                    curve: curves[i % 4],
                    over: overs[i % 3],
                    length: (i * 13) as f32 / 10.0,
                    from_measured: i % 2 == 0,
                }),
                duration_s: (5 + i * 299) as f32 / 10.0,
                exits: (0..4)
                    .map(|j| Exit {
                        measure: measures[j],
                        op: if (i + j) % 2 == 0 { Op::Gte } else { Op::Lte },
                        value: match measures[j] {
                            Measure::Weight => (100 + i * 17) as f32 / 10.0,
                            Measure::Ratio => (100 + i * 13) as f32 / 100.0,
                            Measure::Pressure => (50 + i * 91) as f32 / 100.0,
                            _ => (30 + i * 137) as f32 / 100.0,
                        },
                    })
                    .collect(),
            }
        })
        .collect();
    Profile {
        format: 1,
        name: "é".repeat(16),
        basket: "panier de 24 caractères.".into(),
        dose_g: Some(18.3),
        temperature_c: 93.5,
        stop_lead_g: 4.5,
        phases,
    }
}

#[test]
fn full_profile_roundtrips() {
    let p = full_profile();
    assert_eq!(p.validate(), Ok(()), "profil plein valide");
    assert_eq!(p.phases.len(), 10);
    assert!(p.phases.iter().all(|ph| ph.exits.len() == 4));
    assert_eq!(roundtrip(&p), p);
}

#[test]
fn long_utf8_texts_roundtrip() {
    let mut p = default_profile();
    p.name = "😀".repeat(8);
    p.basket = "日本語".repeat(3);
    p.phases[0].name = "é".repeat(16);
    let q = roundtrip(&p);
    assert_eq!(q, p);
    assert_eq!(q.validate(), Ok(()));
}

#[test]
fn values_land_on_the_format_step() {
    let mut p = default_profile();
    p.phases[0].pump.flow_ml_s = Some(Level::Value(4.5004));
    p.phases[3].exits[0].value = 19.96;
    let q = roundtrip(&p);
    assert_eq!(q.phases[0].pump.flow_ml_s, Some(Level::Value(4.5)));
    assert_eq!(q.phases[3].exits[0].value, 20.0);
}

#[test]
fn extreme_values_roundtrip() {
    let mut p = default_profile();
    p.temperature_c = 95.0;
    p.stop_lead_g = 20.0;
    p.dose_g = Some(30.0);
    p.phases[0].duration_s = 300.0;
    p.phases[2].transition.as_mut().unwrap().length = 500.0;
    p.phases[3].exits[0].value = 200.0;
    p.phases[3].exits.push(Exit {
        measure: Measure::Pumped,
        op: Op::Lte,
        value: 500.0,
    });
    assert_eq!(p.validate(), Ok(()));
    assert_eq!(roundtrip(&p), p);
}

#[test]
fn bad_blobs_are_refused() {
    let good = encode(&default_profile());
    assert_eq!(decode(&good[..good.len() - 1]), Err(DecodeError::Length));
    assert_eq!(decode(&[]), Err(DecodeError::Length));
    let mut b = good;
    b[0] = 9;
    assert_eq!(decode(&b), Err(DecodeError::Version));
    let mut b = good;
    b[6] = 11;
    assert_eq!(decode(&b), Err(DecodeError::Count));
    let mut b = good;
    b[7] = 0xFF; // UTF-8 invalide
    assert_eq!(decode(&b), Err(DecodeError::Utf8));
    let mut b = good;
    b[7 + 31] = b'x'; // octet après un zéro
    assert_eq!(decode(&b), Err(DecodeError::Padding));
    let mut b = good;
    b[71 + 33] |= 5 << 4; // cinq conditions
    assert_eq!(decode(&b), Err(DecodeError::Count));
    let mut b = good;
    b[71 + 32] |= 3 << 2; // mode de pompe inconnu
    assert_eq!(decode(&b), Err(DecodeError::Enum));
}

#[test]
fn decode_never_panics_on_noise() {
    let mut seed = 0x1234_5678u32;
    for _ in 0..2000 {
        let mut b = [0u8; PROFILE_BLOB_LEN];
        for x in b.iter_mut() {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *x = (seed >> 24) as u8;
        }
        b[0] = 1;
        let _ = decode(&b);
    }
}
