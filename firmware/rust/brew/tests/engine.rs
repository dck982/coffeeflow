//! Moteur de phases : séquencement, conditions, transitions et régulation,
//! sur un modèle simple (pompe à 0,112 ml/s par %, galette résistive) et sur
//! des mesures écrites à la main.

use brew::{
    Control, Curve, Engine, EngineParams, EngineStop, Exit, Inputs, Kind, Level, Measure, Op,
    Outputs, Over, Phase, Profile, Pump, Regulation, Transition, default_profile,
};

// ----- Modèle de pompe et de galette -----

const PUMP_ML_S_PER_PCT: f32 = 0.112;
/// Volume qui remplit le haut du groupe à 0 bar.
const FILL_ML: f32 = 12.0;
/// Volume qui mouille la galette avant la première goutte.
const DROP_DELAY_ML: f32 = 3.0;
/// Compliance du circuit, ml par bar.
const COMPLIANCE_ML_PER_BAR: f32 = 0.5;
/// Conductances de la galette et de la fuite interne de la pompe, ml/s par
/// bar. La fuite tourne dans la pompe : le Digmesa, en amont, ne compte que
/// le débit net, comme sur les plateaux mesurés (1,45 ml/s au Digmesa pour
/// 1,42 g/s en tasse le 6/12/2026, avec ≈ 5 ml/s de fuite).
const PUCK_ML_S_PER_BAR: f32 = 1.0 / 7.5;
const LEAK_ML_S_PER_BAR: f32 = 1.0 / 2.0;

#[derive(Default)]
struct Rig {
    cmd_pct: f32,
    pumped_ml: f32,
    pressure_bar: f32,
    weight_g: f32,
    flow_ml_s: f32,
}

impl Rig {
    fn advance(&mut self, dt_s: f32) {
        let steps = (dt_s / 0.01).round() as usize;
        for _ in 0..steps {
            let dt = 0.01;
            // Pompe arrêtée ou trop lente, la fuite refoule vers l'amont :
            // la pression retombe, le Digmesa ne compte rien.
            let net_ml_s = self.cmd_pct * PUMP_ML_S_PER_PCT - self.pressure_bar * LEAK_ML_S_PER_BAR;
            self.flow_ml_s = net_ml_s.max(0.0);
            self.pumped_ml += self.flow_ml_s * dt;
            if self.pumped_ml < FILL_ML {
                self.pressure_bar = 0.0;
                continue;
            }
            self.pressure_bar +=
                (net_ml_s - self.pressure_bar * PUCK_ML_S_PER_BAR) / COMPLIANCE_ML_PER_BAR * dt;
            self.pressure_bar = self.pressure_bar.max(0.0);
            if self.pumped_ml >= FILL_ML + DROP_DELAY_ML {
                self.weight_g += self.pressure_bar * PUCK_ML_S_PER_BAR * dt;
            }
        }
    }
}

struct Sim {
    rig: Rig,
    engine: Engine,
    now_ms: u64,
    last: Outputs,
}

impl Sim {
    fn new(profile: &Profile, params: EngineParams) -> Self {
        Self {
            rig: Rig::default(),
            engine: Engine::new(profile, params, 0),
            now_ms: 0,
            last: Outputs::default(),
        }
    }

    /// Un pas de 50 ms ; la pression arrive toutes les 100 ms.
    fn step(&mut self) -> Outputs {
        let inputs = Inputs {
            pressure_bar: Some(self.rig.pressure_bar),
            pressure_sample_ms: self.now_ms / 100 * 100,
            pump_flow_ml_s: self.rig.flow_ml_s,
            pumped_ml: self.rig.pumped_ml,
            weight_g: Some(self.rig.weight_g),
        };
        let out = self.engine.tick(self.now_ms, &inputs);
        self.rig.cmd_pct = out.pump_pct;
        self.rig.advance(0.05);
        self.now_ms += 50;
        self.last = out;
        out
    }

    /// Avance jusqu'à `until_ms`, en rendant tous les pas.
    fn run(&mut self, until_ms: u64) -> Vec<(u64, Outputs, f32, f32)> {
        let mut trace = Vec::new();
        while self.now_ms < until_ms {
            let t = self.now_ms;
            let out = self.step();
            trace.push((t, out, self.rig.pressure_bar, self.rig.flow_ml_s));
        }
        trace
    }
}

// ----- Constructeurs de profils -----

fn exit(measure: Measure, op: Op, value: f32) -> Exit {
    Exit { measure, op, value }
}

fn pump(control: Control, pressure: Option<Level>, flow: Option<Level>) -> Pump {
    Pump {
        control,
        pressure_bar: pressure,
        flow_ml_s: flow,
    }
}

fn v(x: f32) -> Option<Level> {
    Some(Level::Value(x))
}

fn phase(kind: Kind, pump: Pump, duration_s: f32, exits: Vec<Exit>) -> Phase {
    Phase {
        name: "p".into(),
        kind,
        pump,
        transition: None,
        duration_s,
        exits,
    }
}

fn with_transition(mut p: Phase, curve: Curve, over: Over, length: f32, measured: bool) -> Phase {
    p.transition = Some(Transition {
        curve,
        over,
        length,
        from_measured: measured,
    });
    p
}

fn profile(phases: Vec<Phase>) -> Profile {
    Profile {
        format: 1,
        name: "essai".into(),
        basket: String::new(),
        dose_g: Some(10.0),
        temperature_c: 90.0,
        stop_lead_g: 0.5,
        phases,
    }
}

/// Phase qui ne finit jamais avant `duration_s`.
fn timed(kind: Kind, pump: Pump, duration_s: f32) -> Phase {
    phase(kind, pump, duration_s, vec![])
}

/// Dernière phase qui porte le poids cible (30 g) pour que le profil soit
/// valide et le poids cible connu.
fn finale() -> Phase {
    phase(
        Kind::Brew,
        pump(Control::Pressure, v(1.0), None),
        300.0,
        vec![exit(Measure::Weight, Op::Gte, 30.0)],
    )
}

// ----- Mesures écrites à la main -----

/// Pas manuel : la pression et le poids sont donnés, l'horloge avance de
/// 50 ms.
struct Manual {
    engine: Engine,
    now_ms: u64,
    pressure: Option<f32>,
    weight: Option<f32>,
    flow: f32,
    pumped: f32,
}

impl Manual {
    fn new(profile: &Profile) -> Self {
        Self {
            engine: Engine::new(profile, EngineParams::default(), 0),
            now_ms: 0,
            pressure: Some(0.0),
            weight: Some(100.0),
            flow: 0.0,
            pumped: 0.0,
        }
    }

    fn tick(&mut self) -> Outputs {
        let out = self.engine.tick(
            self.now_ms,
            &Inputs {
                pressure_bar: self.pressure,
                pressure_sample_ms: self.now_ms / 100 * 100,
                pump_flow_ml_s: self.flow,
                pumped_ml: self.pumped,
                weight_g: self.weight,
            },
        );
        self.now_ms += 50;
        out
    }

    fn run_ms(&mut self, ms: u64) -> Outputs {
        let until = self.now_ms + ms;
        let mut out = Outputs::default();
        while self.now_ms < until {
            out = self.tick();
        }
        out
    }
}

fn near(a: f32, b: f32, tol: f32) {
    assert!((a - b).abs() <= tol, "{a} loin de {b} (±{tol})");
}

// ----- Modes -----

#[test]
fn off_stops_the_pump() {
    let p = profile(vec![
        timed(Kind::Filling, pump(Control::Off, None, None), 2.0),
        finale(),
    ]);
    let mut sim = Sim::new(&p, EngineParams::default());
    for (_, out, _, _) in sim.run(2000) {
        assert_eq!(out.pump_pct, 0.0);
        assert_eq!(out.regulation, Regulation::Off);
        assert_eq!(out.phase_index, 0);
    }
    let out = sim.step();
    assert_eq!(out.phase_index, 1);
    assert!(out.phase_changed);
}

#[test]
fn pressure_mode_holds_setpoint() {
    let p = profile(vec![timed(
        Kind::Brew,
        pump(Control::Pressure, v(5.0), None),
        20.0,
    )]);
    let mut sim = Sim::new(&p, EngineParams::default());
    let trace = sim.run(19_000);
    let (_, out, pressure, _) = trace.last().unwrap();
    near(*pressure, 5.0, 0.1);
    assert_eq!(out.regulation, Regulation::Pressure);
    near(out.pressure_setpoint_bar.unwrap(), 5.0, 1e-6);
    let peak = trace.iter().map(|t| t.2).fold(0.0, f32::max);
    assert!(peak < 5.6, "pic {peak}");
}

#[test]
fn pump_flow_mode_matches_settled_flow() {
    // 4,5 ml/s demandent 4,5 / 0,112 = 40,2 % à 0 bar : l'anticipation
    // seule, sans fuite à compenser.
    let p = profile(vec![timed(
        Kind::Filling,
        pump(Control::Flow, None, v(4.5)),
        6.0,
    )]);
    let mut sim = Sim::new(&p, EngineParams::default());
    // Le remplissage dure 2,7 s à 0 bar ; au-delà, la galette monte à 7 bar
    // et la bande de la limite à 10 bar commencerait à retenir la pompe.
    let trace = sim.run(3_000);
    for (_, out, pressure, _) in &trace {
        assert_eq!(out.regulation, Regulation::PumpFlow);
        if *pressure == 0.0 {
            near(out.pump_pct, 40.2, 0.5);
        }
    }
    let last_free = trace.iter().rev().find(|t| t.2 == 0.0).unwrap();
    near(last_free.3, 4.5, 0.1);
}

#[test]
fn pump_flow_corrects_a_slower_pump() {
    // Pompe à 0,10 ml/s par % : l'anticipation seule donnerait 4,0 ml/s.
    let p = profile(vec![timed(
        Kind::Filling,
        pump(Control::Flow, None, v(4.5)),
        30.0,
    )]);
    let mut sim = Sim::new(&p, EngineParams::default());
    let mut flow = 0.0;
    while sim.now_ms < 25_000 {
        let inputs = Inputs {
            pressure_bar: Some(0.0),
            pressure_sample_ms: sim.now_ms / 100 * 100,
            pump_flow_ml_s: flow,
            pumped_ml: 0.0,
            weight_g: Some(0.0),
        };
        let out = sim.engine.tick(sim.now_ms, &inputs);
        flow = out.pump_pct * 0.10;
        sim.now_ms += 50;
    }
    near(flow, 4.5, 0.15);
}

#[test]
fn cup_flow_mode_regulates_through_pressure() {
    // Pression de 3 bar jusqu'à la première goutte, puis 1,0 g/s en tasse :
    // la galette de 7,5 bar·s/g le donne vers 7,5 bar.
    let p = profile(vec![
        timed(
            Kind::Preinfusion,
            pump(Control::Pressure, v(3.0), None),
            6.0,
        ),
        phase(
            Kind::Brew,
            pump(Control::Flow, v(9.0), v(1.0)),
            60.0,
            vec![exit(Measure::Weight, Op::Gte, 30.0)],
        ),
    ]);
    let mut sim = Sim::new(&p, EngineParams::default());
    let trace = sim.run(55_000);
    let cup_phase: Vec<_> = trace
        .iter()
        .filter(|t| t.1.phase_index == 1 && t.1.done.is_none())
        .collect();
    assert!(
        cup_phase
            .iter()
            .any(|t| t.1.regulation == Regulation::CupFlow)
    );
    let last = cup_phase.last().unwrap();
    assert_eq!(last.1.regulation, Regulation::CupFlow);
    near(last.1.cup_flow_g_s.unwrap(), 1.0, 0.2);
    near(last.2, 7.5, 1.0);
    // La consigne partait de la pression mesurée à la tasse.
    let first = cup_phase
        .iter()
        .find(|t| t.1.regulation == Regulation::CupFlow)
        .unwrap();
    near(first.1.pressure_setpoint_bar.unwrap(), first.2, 1.0);
}

// ----- Conditions de fin -----

#[test]
fn weight_exit() {
    let p = profile(vec![
        phase(
            Kind::Filling,
            pump(Control::Pressure, v(2.0), None),
            60.0,
            vec![exit(Measure::Weight, Op::Gte, 2.0)],
        ),
        finale(),
    ]);
    let mut m = Manual::new(&p);
    m.weight = Some(100.0);
    assert_eq!(m.run_ms(500).phase_index, 0);
    m.weight = Some(101.9);
    assert_eq!(m.run_ms(500).phase_index, 0);
    m.weight = Some(102.0);
    let out = m.tick();
    assert_eq!(out.phase_index, 1);
    assert!(out.phase_changed);
}

#[test]
fn ratio_exit() {
    // Dose de 10 g : ratio 0,25 = 2,5 g.
    let p = profile(vec![
        phase(
            Kind::Filling,
            pump(Control::Pressure, v(2.0), None),
            60.0,
            vec![exit(Measure::Ratio, Op::Gte, 0.25)],
        ),
        finale(),
    ]);
    let mut m = Manual::new(&p);
    m.weight = Some(0.0);
    m.run_ms(200);
    m.weight = Some(2.4);
    assert_eq!(m.run_ms(200).phase_index, 0);
    m.weight = Some(2.5);
    assert_eq!(m.run_ms(100).phase_index, 1);
}

#[test]
fn weight_exit_ignored_without_scale() {
    let p = profile(vec![
        phase(
            Kind::Filling,
            pump(Control::Pressure, v(2.0), None),
            60.0,
            vec![exit(Measure::Weight, Op::Gte, 0.0)],
        ),
        finale(),
    ]);
    let mut m = Manual::new(&p);
    m.weight = None;
    assert_eq!(m.run_ms(1000).phase_index, 0);
    m.weight = Some(5.0);
    assert_eq!(m.run_ms(100).phase_index, 1);
}

#[test]
fn pressure_exit_needs_two_consecutive_samples() {
    let p = profile(vec![
        phase(
            Kind::Filling,
            pump(Control::Pressure, v(2.0), None),
            60.0,
            vec![exit(Measure::Pressure, Op::Gte, 0.8)],
        ),
        finale(),
    ]);
    let mut m = Manual::new(&p);
    m.run_ms(1500);
    // Une mesure isolée ne suffit pas.
    m.pressure = Some(1.0);
    assert_eq!(m.run_ms(100).phase_index, 0);
    m.pressure = Some(0.5);
    assert_eq!(m.run_ms(500).phase_index, 0);
    // 150 ms de pression au-dessus : trois pas de 50 ms, puis la sortie.
    m.pressure = Some(1.0);
    assert_eq!(m.tick().phase_index, 0);
    assert_eq!(m.tick().phase_index, 0);
    assert_eq!(m.tick().phase_index, 0);
    assert_eq!(m.tick().phase_index, 1);
}

#[test]
fn pressure_exit_is_not_evaluated_during_the_first_second() {
    let p = profile(vec![
        phase(
            Kind::Filling,
            pump(Control::Pressure, v(2.0), None),
            60.0,
            vec![exit(Measure::Pressure, Op::Gte, 0.8)],
        ),
        finale(),
    ]);
    let mut m = Manual::new(&p);
    m.pressure = Some(1.4);
    // La pression au repos retombe pendant la garde.
    assert_eq!(m.run_ms(1000).phase_index, 0);
    // Elle compte ensuite : 150 ms plus tard, la phase finit.
    m.run_ms(150);
    assert_eq!(m.tick().phase_index, 1);
}

#[test]
fn pressure_exit_lte_has_no_guard() {
    let p = profile(vec![
        phase(
            Kind::Filling,
            pump(Control::Pressure, v(2.0), None),
            60.0,
            vec![exit(Measure::Pressure, Op::Lte, 0.5)],
        ),
        finale(),
    ]);
    let mut m = Manual::new(&p);
    m.pressure = Some(0.2);
    assert_eq!(m.run_ms(300).phase_index, 1);
}

#[test]
fn invalid_pressure_sensor_is_safe() {
    let p = profile(vec![
        phase(
            Kind::Filling,
            pump(Control::Pressure, v(5.0), None),
            60.0,
            vec![exit(Measure::Pressure, Op::Gte, 0.0)],
        ),
        finale(),
    ]);
    let mut m = Manual::new(&p);
    m.pressure = None;
    let out = m.run_ms(3000);
    assert_eq!(out.phase_index, 0);
    assert_eq!(out.pump_pct, 15.0);
    assert_eq!(out.regulation, Regulation::Pressure);
    m.pressure = Some(0.0);
    assert_eq!(m.run_ms(300).phase_index, 1);
}

#[test]
fn flow_exit_uses_digmesa_before_the_ramp() {
    let p = profile(vec![
        phase(
            Kind::Filling,
            pump(Control::Pressure, v(2.0), None),
            60.0,
            vec![exit(Measure::Flow, Op::Gte, 3.0)],
        ),
        finale(),
    ]);
    let mut m = Manual::new(&p);
    m.flow = 2.9;
    assert_eq!(m.run_ms(300).phase_index, 0);
    m.flow = 3.0;
    assert_eq!(m.tick().phase_index, 1);
}

#[test]
fn flow_exit_uses_cup_flow_in_brew() {
    // Digmesa à 5 ml/s, balance à 1 g/s, pression stable : l'estimation en
    // tasse vaut 1 g/s et c'est elle que la condition lit.
    let ramp = |kind| {
        profile(vec![
            phase(
                kind,
                pump(Control::Pressure, v(2.0), None),
                60.0,
                vec![exit(Measure::Flow, Op::Lte, 1.5)],
            ),
            finale(),
        ])
    };
    for (kind, expected) in [(Kind::Preinfusion, 0), (Kind::Ramp, 1), (Kind::Brew, 1)] {
        let mut m = Manual::new(&ramp(kind));
        m.pressure = Some(2.0);
        m.flow = 5.0;
        let mut weight = 0.0;
        let mut out = Outputs::default();
        for _ in 0..80 {
            weight += 1.0 * 0.05;
            m.weight = Some(100.0 + weight);
            m.pumped += 5.0 * 0.05;
            out = m.tick();
        }
        assert_eq!(out.phase_index, expected, "{kind:?}");
    }
}

#[test]
fn pumped_exit_counts_from_the_phase_start() {
    let p = profile(vec![
        timed(Kind::Filling, pump(Control::Off, None, None), 1.0),
        phase(
            Kind::Preinfusion,
            pump(Control::Pressure, v(2.0), None),
            60.0,
            vec![exit(Measure::Pumped, Op::Gte, 10.0)],
        ),
        finale(),
    ]);
    let mut m = Manual::new(&p);
    m.pumped = 50.0;
    m.run_ms(1100);
    assert_eq!(m.tick().phase_index, 1);
    m.pumped = 59.9;
    assert_eq!(m.tick().phase_index, 1);
    m.pumped = 60.0;
    assert_eq!(m.tick().phase_index, 2);
}

#[test]
fn duration_ends_the_phase() {
    let p = profile(vec![
        timed(Kind::Filling, pump(Control::Pressure, v(2.0), None), 2.5),
        finale(),
    ]);
    let mut m = Manual::new(&p);
    assert_eq!(m.run_ms(2500).phase_index, 0);
    assert_eq!(m.tick().phase_index, 1);
}

#[test]
fn several_phases_end_in_the_same_step() {
    // Comme Adaptive : « poids ≥ 3 » dans chaque phase.
    let weight_exit = || vec![exit(Measure::Weight, Op::Gte, 3.0)];
    let p = profile(vec![
        phase(
            Kind::Filling,
            pump(Control::Flow, None, v(5.0)),
            20.0,
            weight_exit(),
        ),
        phase(
            Kind::Preinfusion,
            pump(Control::Flow, None, v(3.0)),
            20.0,
            weight_exit(),
        ),
        phase(
            Kind::Ramp,
            pump(Control::Pressure, v(9.0), None),
            20.0,
            weight_exit(),
        ),
        finale(),
    ]);
    let mut m = Manual::new(&p);
    m.weight = Some(100.0);
    m.run_ms(500);
    m.weight = Some(103.5);
    let out = m.tick();
    assert_eq!(out.phase_index, 3);
    assert!(out.phase_changed);
    assert_eq!(out.done, None);
    // Chaque phase finie lit le poids d'entrée à nouveau : la dernière tient.
    assert_eq!(m.run_ms(500).phase_index, 3);
}

#[test]
fn every_phase_done_in_one_step_is_phases_done() {
    let exit_weight = || vec![exit(Measure::Weight, Op::Gte, 3.0)];
    let mut last = finale();
    last.exits = exit_weight();
    let p = profile(vec![
        phase(
            Kind::Filling,
            pump(Control::Flow, None, v(5.0)),
            20.0,
            exit_weight(),
        ),
        last,
    ]);
    let mut p = p;
    // Le poids cible reste loin : seule la fin des phases arrête.
    p.phases[1]
        .exits
        .push(exit(Measure::Weight, Op::Gte, 100.0));
    let mut m = Manual::new(&p);
    m.run_ms(500);
    m.weight = Some(103.0);
    let out = m.tick();
    assert_eq!(out.done, Some(EngineStop::PhasesDone));
    assert_eq!(out.pump_pct, 0.0);
    assert_eq!(out.phase_index, 1);
    // Une fois fini, le moteur reste arrêté.
    assert_eq!(m.tick().done, Some(EngineStop::PhasesDone));
}

#[test]
fn target_weight_minus_lead_stops() {
    let p = profile(vec![timed(
        Kind::Brew,
        pump(Control::Pressure, v(5.0), None),
        60.0,
    )]);
    // Pas de condition au poids : le poids cible n'existe pas.
    let mut m = Manual::new(&p);
    m.weight = Some(500.0);
    assert_eq!(m.run_ms(500).done, None);

    let mut p = default_profile();
    p.stop_lead_g = 1.0;
    let mut m = Manual::new(&p);
    assert_eq!(m.engine.stop_weight_g(), Some(19.0));
    m.weight = Some(0.0);
    m.run_ms(100);
    m.weight = Some(18.9);
    assert_eq!(m.tick().done, None);
    m.weight = Some(19.0);
    let out = m.tick();
    assert_eq!(out.done, Some(EngineStop::TargetWeight));
    assert_eq!(out.pump_pct, 0.0);
}

// ----- Transitions -----

/// Phase A (pression 2 bar, finie par le poids) puis phase B à 8 bar avec une
/// transition ; rend le moteur pendant la phase B, 0 s après l'entrée.
fn ramp_rig(curve: Curve, over: Over, length: f32) -> Manual {
    let mut b = phase(
        Kind::Brew,
        pump(Control::Pressure, v(8.0), None),
        6.0,
        vec![exit(Measure::Weight, Op::Gte, 30.0)],
    );
    b = with_transition(b, curve, over, length, false);
    let a = phase(
        Kind::Filling,
        pump(Control::Pressure, v(2.0), None),
        60.0,
        vec![exit(Measure::Weight, Op::Gte, 1.0)],
    );
    let mut m = Manual::new(&profile(vec![a, b]));
    m.pressure = Some(2.0);
    m.run_ms(500);
    m.weight = Some(101.0);
    m
}

fn setpoint_at(m: &mut Manual, ms_after_entry: u64) -> f32 {
    let entry = m.tick();
    assert_eq!(entry.phase_index, 1);
    let mut out = entry;
    for _ in 0..ms_after_entry / 50 {
        out = m.tick();
    }
    out.pressure_setpoint_bar.unwrap()
}

#[test]
fn curves_shape_the_setpoint() {
    // De 2 à 8 bar sur 4 s ; t = 0,25 à 1 s, 0,5 à 2 s, 1 à 4 s.
    let cases = [
        (Curve::Linear, [3.5, 5.0, 8.0]),
        (Curve::EaseIn, [2.0 + 6.0 * 0.0625, 2.0 + 6.0 * 0.25, 8.0]),
        (Curve::EaseOut, [2.0 + 6.0 * 0.4375, 2.0 + 6.0 * 0.75, 8.0]),
        (Curve::EaseInOut, [2.0 + 6.0 * 0.125, 5.0, 8.0]),
    ];
    for (curve, expected) in cases {
        for (ms, want) in [1000u64, 2000, 4000].into_iter().zip(expected) {
            let mut m = ramp_rig(curve, Over::Time, 4.0);
            let got = setpoint_at(&mut m, ms);
            // Le pas de 50 ms de l'entrée décale le temps d'un pas au plus.
            near(got, want, 0.35);
        }
    }
}

#[test]
fn ease_in_out_second_half() {
    let mut m = ramp_rig(Curve::EaseInOut, Over::Time, 4.0);
    // t = 0,75 à 3 s : 1 − 2 × 0,25² = 0,875.
    near(setpoint_at(&mut m, 3000), 2.0 + 6.0 * 0.875, 0.3);
}

#[test]
fn no_transition_changes_immediately() {
    let a = phase(
        Kind::Filling,
        pump(Control::Pressure, v(2.0), None),
        60.0,
        vec![exit(Measure::Weight, Op::Gte, 1.0)],
    );
    let b = timed(Kind::Brew, pump(Control::Pressure, v(8.0), None), 4.0);
    let mut m = Manual::new(&profile(vec![a, b, finale()]));
    m.pressure = Some(2.0);
    m.run_ms(500);
    m.weight = Some(101.0);
    assert_eq!(m.tick().pressure_setpoint_bar, Some(8.0));
}

#[test]
fn zero_length_time_ramp_uses_the_phase_duration() {
    let mut m = ramp_rig(Curve::Linear, Over::Time, 0.0);
    near(setpoint_at(&mut m, 2000), 4.0, 0.35);
}

#[test]
fn ramp_over_weight() {
    // Condition « poids ≥ 5 » dans la phase B, entrée à 1 g gagné : 4 g de
    // longueur quand `length` vaut 0.
    let build = |length| {
        let a = phase(
            Kind::Filling,
            pump(Control::Pressure, v(2.0), None),
            60.0,
            vec![exit(Measure::Weight, Op::Gte, 1.0)],
        );
        let b = with_transition(
            phase(
                Kind::Brew,
                pump(Control::Pressure, v(8.0), None),
                60.0,
                vec![
                    exit(Measure::Weight, Op::Gte, 5.0),
                    exit(Measure::Weight, Op::Gte, 30.0),
                ],
            ),
            Curve::Linear,
            Over::Weight,
            length,
            false,
        );
        let mut m = Manual::new(&profile(vec![a, b]));
        m.pressure = Some(2.0);
        m.weight = Some(100.0);
        m.run_ms(500);
        m.weight = Some(101.0);
        m.tick();
        m
    };
    for length in [0.0, 4.0] {
        let mut m = build(length);
        m.weight = Some(103.0);
        near(m.tick().pressure_setpoint_bar.unwrap(), 5.0, 1e-4);
    }
    // Une longueur propre : 2 g sur 2 g, la consigne a rejoint 8 bar.
    let mut m = build(2.0);
    m.weight = Some(103.0);
    near(m.tick().pressure_setpoint_bar.unwrap(), 8.0, 1e-4);
}

#[test]
fn ramp_over_pumped() {
    let build = |length| {
        let a = phase(
            Kind::Filling,
            pump(Control::Pressure, v(2.0), None),
            60.0,
            vec![exit(Measure::Weight, Op::Gte, 1.0)],
        );
        let b = with_transition(
            phase(
                Kind::Brew,
                pump(Control::Pressure, v(8.0), None),
                60.0,
                vec![exit(Measure::Pumped, Op::Gte, 12.0)],
            ),
            Curve::Linear,
            Over::Pumped,
            length,
            false,
        );
        let mut m = Manual::new(&profile(vec![a, b, finale()]));
        m.pressure = Some(2.0);
        m.pumped = 20.0;
        m.run_ms(500);
        m.weight = Some(101.0);
        m.tick();
        m
    };
    for length in [0.0, 12.0] {
        let mut m = build(length);
        m.pumped = 23.0;
        near(m.tick().pressure_setpoint_bar.unwrap(), 3.5, 1e-4);
    }
}

#[test]
fn ramp_without_matching_exit_is_immediate() {
    let a = phase(
        Kind::Filling,
        pump(Control::Pressure, v(2.0), None),
        60.0,
        vec![exit(Measure::Weight, Op::Gte, 1.0)],
    );
    let b = with_transition(
        timed(Kind::Brew, pump(Control::Pressure, v(8.0), None), 60.0),
        Curve::Linear,
        Over::Pumped,
        0.0,
        false,
    );
    let mut m = Manual::new(&profile(vec![a, b, finale()]));
    m.pressure = Some(2.0);
    m.run_ms(500);
    m.weight = Some(101.0);
    assert_eq!(m.tick().pressure_setpoint_bar, Some(8.0));
}

#[test]
fn ramp_starts_from_the_running_ramp_of_the_previous_phase() {
    // Phase B : 2 → 6 bar sur 4 s, finie à 2 s par le poids (4 bar atteints).
    // Phase C : 10 bar sur 4 s depuis 4 bar, la rampe en cours de B comprise.
    let a = phase(
        Kind::Filling,
        pump(Control::Pressure, v(2.0), None),
        60.0,
        vec![exit(Measure::Weight, Op::Gte, 1.0)],
    );
    let b = with_transition(
        phase(
            Kind::Preinfusion,
            pump(Control::Pressure, v(6.0), None),
            60.0,
            vec![exit(Measure::Weight, Op::Gte, 2.0)],
        ),
        Curve::Linear,
        Over::Time,
        4.0,
        false,
    );
    let c = with_transition(
        phase(
            Kind::Brew,
            pump(Control::Pressure, v(10.0), None),
            60.0,
            vec![exit(Measure::Weight, Op::Gte, 30.0)],
        ),
        Curve::Linear,
        Over::Time,
        4.0,
        false,
    );
    let mut m = Manual::new(&profile(vec![a, b, c]));
    m.pressure = Some(1.0);
    m.run_ms(500);
    m.weight = Some(101.0);
    m.tick();
    m.run_ms(2000);
    m.weight = Some(102.0);
    let out = m.tick();
    assert_eq!(out.phase_index, 2);
    // B était à 2 + 4 × (2,05 / 4) ≈ 4,05 bar.
    near(out.pressure_setpoint_bar.unwrap(), 4.05, 0.15);
}

#[test]
fn from_measured_starts_at_the_measure() {
    let a = phase(
        Kind::Filling,
        pump(Control::Pressure, v(2.0), None),
        60.0,
        vec![exit(Measure::Weight, Op::Gte, 1.0)],
    );
    let b = with_transition(
        timed(Kind::Brew, pump(Control::Pressure, v(8.0), None), 60.0),
        Curve::Linear,
        Over::Time,
        6.0,
        true,
    );
    let mut m = Manual::new(&profile(vec![a, b, finale()]));
    m.pressure = Some(1.2);
    m.run_ms(500);
    m.weight = Some(101.0);
    // La consigne précédente était 2 bar ; la mesure vaut 1,2.
    near(m.tick().pressure_setpoint_bar.unwrap(), 1.2, 1e-4);
}

#[test]
fn mode_change_starts_from_the_measure() {
    let a = phase(
        Kind::Filling,
        pump(Control::Flow, None, v(4.0)),
        60.0,
        vec![exit(Measure::Weight, Op::Gte, 1.0)],
    );
    let b = with_transition(
        timed(Kind::Brew, pump(Control::Pressure, v(8.0), None), 60.0),
        Curve::Linear,
        Over::Time,
        6.0,
        false,
    );
    let mut m = Manual::new(&profile(vec![a, b, finale()]));
    m.pressure = Some(1.7);
    m.run_ms(500);
    m.weight = Some(101.0);
    near(m.tick().pressure_setpoint_bar.unwrap(), 1.7, 1e-4);
}

#[test]
fn hold_takes_the_measure_at_entry() {
    // Consigne de pression « hold » et limite de débit « hold ».
    let a = phase(
        Kind::Filling,
        pump(Control::Pressure, v(2.0), None),
        60.0,
        vec![exit(Measure::Weight, Op::Gte, 1.0)],
    );
    let b = timed(
        Kind::Preinfusion,
        pump(Control::Pressure, Some(Level::Hold), Some(Level::Hold)),
        60.0,
    );
    let mut m = Manual::new(&profile(vec![a, b, finale()]));
    m.pressure = Some(1.3);
    m.flow = 2.2;
    m.run_ms(500);
    m.weight = Some(101.0);
    let out = m.tick();
    assert_eq!(out.phase_index, 1);
    near(out.flow_setpoint_ml_s.unwrap(), 2.2, 1e-4);
    // La pression ensuite change : la consigne reste celle de l'entrée.
    m.pressure = Some(5.0);
    m.flow = 0.5;
    let out = m.run_ms(500);
    near(out.flow_setpoint_ml_s.unwrap(), 2.2, 1e-4);
    // Pression au-dessus de la consigne tenue (1,3) : le PI retient la pompe.
    near(out.pressure_setpoint_bar.unwrap(), 1.3, 1e-4);
}

#[test]
fn hold_pressure_limit_in_a_flow_phase() {
    let a = phase(
        Kind::Filling,
        pump(Control::Pressure, v(2.0), None),
        60.0,
        vec![exit(Measure::Weight, Op::Gte, 1.0)],
    );
    let b = timed(
        Kind::Preinfusion,
        pump(Control::Flow, Some(Level::Hold), v(3.0)),
        60.0,
    );
    let mut m = Manual::new(&profile(vec![a, b, finale()]));
    m.pressure = Some(1.5);
    m.run_ms(500);
    m.weight = Some(101.0);
    m.tick();
    // La pression dépasse la limite tenue de 1,5 bar : la limite retient.
    m.pressure = Some(2.0);
    let out = m.run_ms(300);
    assert_eq!(out.regulation, Regulation::PressureLimit);
    near(out.pressure_setpoint_bar.unwrap(), 1.5, 1e-4);
}

// ----- Contraintes de pompe -----

#[test]
fn pump_floor_applies_to_a_low_pressure() {
    // « Dripping » : 0,1 bar demandé, la pompe tient son plancher.
    let p = profile(vec![
        timed(
            Kind::Preinfusion,
            pump(Control::Pressure, v(0.1), None),
            15.0,
        ),
        finale(),
    ]);
    let mut sim = Sim::new(&p, EngineParams::default());
    let trace = sim.run(14_000);
    let (_, out, pressure, _) = trace.last().unwrap();
    assert_eq!(out.pump_pct, 15.0);
    assert!(*pressure > 0.1);
}

#[test]
fn pump_ceiling_caps_a_high_flow() {
    let p = profile(vec![
        timed(Kind::Filling, pump(Control::Flow, None, v(15.0)), 5.0),
        finale(),
    ]);
    let mut sim = Sim::new(&p, EngineParams::default());
    let trace = sim.run(1_500);
    assert!(trace.iter().all(|t| t.1.pump_pct <= 60.0 + 1e-3));
    assert_eq!(trace.last().unwrap().1.pump_pct, 60.0);

    let mut sim = Sim::new(
        &p,
        EngineParams {
            pump_min_pct: 15.0,
            pump_max_pct: 35.0,
        },
    );
    let trace = sim.run(2_000);
    assert_eq!(trace.last().unwrap().1.pump_pct, 35.0);
}

#[test]
fn only_off_and_zero_flow_stop_the_pump() {
    let p = profile(vec![
        timed(Kind::Filling, pump(Control::Flow, None, v(0.0)), 1.0),
        timed(Kind::Preinfusion, pump(Control::Flow, None, v(0.3)), 1.0),
        finale(),
    ]);
    let mut m = Manual::new(&p);
    let out = m.run_ms(500);
    assert_eq!(out.pump_pct, 0.0);
    // À 15 %, la pompe donne bien plus que 0,3 ml/s.
    m.flow = 1.7;
    assert_eq!(out.regulation, Regulation::Off);
    // 0,3 ml/s donneraient 2,7 % : le plancher tient.
    let out = m.run_ms(1000);
    assert_eq!(out.phase_index, 1);
    assert_eq!(out.pump_pct, 15.0);
}

// ----- Minimum de la consigne et de la limite -----

#[test]
fn flow_setpoint_is_limited_by_pressure() {
    // Pré-infusion convertie : 2,8 ml/s limités à 2,75 bar.
    let p = profile(vec![
        timed(
            Kind::Preinfusion,
            pump(Control::Flow, v(2.75), v(2.8)),
            12.0,
        ),
        finale(),
    ]);
    let mut sim = Sim::new(&p, EngineParams::default());
    let trace = sim.run(11_000);
    let peak = trace.iter().map(|t| t.2).fold(0.0, f32::max);
    assert!(peak <= 2.75 + 0.3, "pic {peak}");
    let (_, out, pressure, _) = trace.last().unwrap();
    near(*pressure, 2.75, 0.1);
    assert_eq!(out.regulation, Regulation::PressureLimit);
    // Sous la limite, c'est le débit qui tient.
    let early = trace.iter().find(|t| t.0 >= 2_500).unwrap();
    assert!(early.1.regulation == Regulation::PumpFlow || early.2 > 2.0);
}

#[test]
fn pressure_setpoint_is_limited_by_flow() {
    // 9 bar demandés, 0,8 ml/s au plus : la galette à 7,5 bar·s/ml ne donne
    // que 6 bar. Un remplissage à 4 ml/s remplit d'abord le haut du groupe.
    let p = profile(vec![
        timed(Kind::Filling, pump(Control::Flow, None, v(4.0)), 3.5),
        timed(
            Kind::Preinfusion,
            pump(Control::Pressure, v(9.0), v(0.8)),
            25.0,
        ),
        finale(),
    ]);
    let mut sim = Sim::new(&p, EngineParams::default());
    let trace = sim.run(24_000);
    let (_, out, pressure, flow) = trace.last().unwrap();
    assert_eq!(out.regulation, Regulation::PumpFlowLimit);
    near(*flow, 0.8, 0.15);
    near(*pressure, 6.0, 0.5);
}

#[test]
fn flow_limit_absent_leaves_the_pressure_loop_alone() {
    let p = profile(vec![
        timed(Kind::Brew, pump(Control::Pressure, v(4.0), None), 8.0),
        finale(),
    ]);
    let mut sim = Sim::new(&p, EngineParams::default());
    let trace = sim.run(7_000);
    assert!(trace.iter().all(|t| t.1.regulation == Regulation::Pressure));
    assert!(trace.iter().all(|t| t.1.flow_setpoint_ml_s.is_none()));
}

#[test]
fn losing_the_limit_loop_does_not_jump_the_command() {
    // La limite de débit retient d'abord (0,8 ml/s, vers 6 bar) ; la phase
    // suivante, même consigne sans limite, reprend la commande sans à-coup.
    let p = profile(vec![
        timed(Kind::Filling, pump(Control::Flow, None, v(4.0)), 3.5),
        timed(
            Kind::Preinfusion,
            pump(Control::Pressure, v(9.0), v(0.8)),
            15.0,
        ),
        timed(Kind::Brew, pump(Control::Pressure, v(9.0), None), 8.0),
        finale(),
    ]);
    let mut sim = Sim::new(&p, EngineParams::default());
    let trace = sim.run(20_000);
    let before = trace.iter().rev().find(|t| t.1.phase_index == 1).unwrap();
    assert_eq!(before.1.regulation, Regulation::PumpFlowLimit);
    let after = trace.iter().find(|t| t.1.phase_index == 2).unwrap();
    assert!(
        (after.1.pump_pct - before.1.pump_pct).abs() < 6.0,
        "{} puis {}",
        before.1.pump_pct,
        after.1.pump_pct
    );
}

// ----- Passage complet du profil par défaut -----

#[test]
fn default_profile_full_run() {
    let p = default_profile();
    let mut sim = Sim::new(&p, EngineParams::default());
    let trace = sim.run(70_000);
    let mut starts = vec![];
    let mut previous = usize::MAX;
    for (t, out, pressure, _) in &trace {
        if out.phase_index != previous {
            starts.push((*t, out.phase_index, *pressure));
            previous = out.phase_index;
        }
        if out.done.is_some() {
            break;
        }
    }
    eprintln!("début des phases (ms, indice, bar) : {starts:?}");
    let order: Vec<_> = starts.iter().map(|s| s.1).collect();
    assert_eq!(order, [0, 1, 2, 3]);

    let done = trace.iter().find(|t| t.1.done.is_some()).unwrap();
    eprintln!("fin à {} ms : {:?}", done.0, done.1.done);
    assert_eq!(done.1.done, Some(EngineStop::TargetWeight));
    assert!(sim.rig.weight_g >= 19.5 - 0.1 && sim.rig.weight_g < 21.0);

    // Remplissage : fin entre 0,8 et 0,95 bar, 4,5 ml/s.
    let filling_end = trace.iter().find(|t| t.1.phase_index == 1).unwrap();
    assert!(filling_end.2 >= 0.8, "{}", filling_end.2);
    // Pré-infusion : 6 s à l'échéance.
    let pre = starts[2].0 - starts[1].0;
    assert!((5_900..=6_100).contains(&pre), "pré-infusion {pre} ms");
    // Pression de la pré-infusion tenue sous la limite de 2,75 bar + 0,3.
    let pre_peak = trace
        .iter()
        .filter(|t| t.1.phase_index == 1)
        .map(|t| t.2)
        .fold(0.0, f32::max);
    eprintln!("pic de pré-infusion {pre_peak:.2} bar");
    assert!(pre_peak < 3.05, "pic de pré-infusion {pre_peak}");
    // Montée : pic sous la limite de la phase et de l'OPV.
    let ramp: Vec<_> = trace.iter().filter(|t| t.1.phase_index == 2).collect();
    let ramp_ms = starts[3].0 - starts[2].0;
    eprintln!("montée {ramp_ms} ms, pré-infusion {pre} ms");
    assert!(ramp_ms < 15_000);
    // Plateau : 9 bar à ± 0,3 pendant l'infusion, après 2 s.
    let plateau: Vec<f32> = trace
        .iter()
        .filter(|t| t.1.phase_index == 3 && t.0 >= starts[3].0 + 2_000 && t.1.done.is_none())
        .map(|t| t.2)
        .collect();
    let peak = trace
        .iter()
        .filter(|t| t.1.phase_index >= 2)
        .map(|t| t.2)
        .fold(0.0, f32::max);
    let (min, max) = plateau
        .iter()
        .fold((f32::MAX, 0.0f32), |(lo, hi), &p| (lo.min(p), hi.max(p)));
    let mean = plateau.iter().sum::<f32>() / plateau.len() as f32;
    eprintln!("pic {peak:.2} bar, plateau {min:.2} à {max:.2} bar (moyenne {mean:.2})");
    assert!(peak < 9.8, "pic {peak}");
    assert!(min > 8.5 && max < 9.3, "plateau {min} à {max}");
    // Après 4 s de phase, la pression a rejoint la consigne.
    for t in trace
        .iter()
        .filter(|t| t.1.phase_index == 3 && t.0 >= starts[3].0 + 4_000 && t.1.done.is_none())
    {
        near(t.2, 9.0, 0.2);
    }
    assert!(!ramp.is_empty());
    // Le plafond de 60 % n'est jamais dépassé.
    assert!(trace.iter().all(|t| t.1.pump_pct <= 60.0 + 1e-3));
}

// ----- Boucle de débit du Digmesa -----

#[test]
fn flow_loop_ignores_the_digmesa_at_phase_entry() {
    // Remplissage à 4,5 ml/s puis pré-infusion à 2,8 ml/s : pendant la
    // première seconde de la pré-infusion, le Digmesa lit encore 4,5 ml/s.
    // La commande reste sur l'anticipation (2,8 / 0,112 = 25 %) au lieu de
    // tomber de 3 × 1,7 = 5 %.
    let p = profile(vec![
        timed(Kind::Filling, pump(Control::Flow, None, v(4.5)), 3.0),
        timed(Kind::Preinfusion, pump(Control::Flow, None, v(2.8)), 6.0),
        finale(),
    ]);
    let mut m = Manual::new(&p);
    m.flow = 4.5;
    m.run_ms(3_000);
    let mut first_second = vec![];
    while m.now_ms < 3_950 {
        let out = m.tick();
        assert_eq!(out.phase_index, 1);
        first_second.push(out.pump_pct);
    }
    for pct in &first_second {
        near(*pct, 25.0, 0.3);
    }
    // Passé la seconde, l'écart compte de nouveau.
    let out = m.run_ms(200);
    assert!(out.pump_pct < 24.0, "{}", out.pump_pct);
}

#[test]
fn flow_loop_holds_while_the_pressure_rises() {
    // Pré-infusion du 6/12/2026 : la pression monte de 1 à 2,3 bar en 5 s
    // et la pompe perd 0,5 ml/s par bar. Le débit tient 2,8 ± 0,3 ml/s dès
    // 1,5 s après l'entrée (2,1 à 2,25 ml/s mesurés avec l'intégrale de 2 s
    // et l'anticipation sans fuite).
    let p = profile(vec![
        timed(Kind::Preinfusion, pump(Control::Flow, None, v(2.8)), 6.0),
        finale(),
    ]);
    let mut engine = Engine::new(&p, EngineParams::default(), 0);
    let mut flow = 0.0;
    let mut now_ms = 0;
    while now_ms < 6_000 {
        let pressure = 1.0 + 1.3 * now_ms as f32 / 5_000.0;
        let out = engine.tick(
            now_ms,
            &Inputs {
                pressure_bar: Some(pressure),
                pressure_sample_ms: now_ms / 100 * 100,
                pump_flow_ml_s: flow,
                pumped_ml: 0.0,
                weight_g: Some(0.0),
            },
        );
        flow = out.pump_pct * PUMP_ML_S_PER_PCT - 0.5 * pressure;
        if now_ms >= 1_500 {
            near(flow, 2.8, 0.3);
        }
        now_ms += 50;
    }
}

#[test]
fn tied_loops_keep_the_setpoint_label() {
    // Infusion à 9 bar limitée à 9 ml/s : la limite ne retient jamais un
    // débit de 1,2 g/s. La boucle de la limite, qui copie la commande, ne
    // doit pas prendre l'étiquette sur un arrondi.
    let p = default_profile();
    let mut sim = Sim::new(&p, EngineParams::default());
    let trace = sim.run(40_000);
    let brew: Vec<_> = trace
        .iter()
        .filter(|t| t.1.phase_index == 3 && t.1.done.is_none())
        .collect();
    assert!(!brew.is_empty());
    for t in brew {
        assert_eq!(t.1.regulation, Regulation::Pressure, "à {} ms", t.0);
    }
}
