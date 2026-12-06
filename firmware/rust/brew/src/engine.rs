//! Moteur de phases : enchaîne les phases d'un profil, résout consignes et
//! transitions et rend la commande de pompe. Il ne connaît ni le bus ni la
//! configuration de l'écran : le temps, les mesures et la commande sont des
//! valeurs simples.
//!
//! Le moteur démarre à la fin de la pré-chauffe. Le poids et le volume de
//! départ sont ceux du premier `tick` ; toutes les mesures de poids du profil
//! (`weight`, `ratio`, anticipation d'arrêt) se comptent depuis là.

use crate::OPV_LIMIT_BAR;
use crate::profile::{Control, Curve, Kind, Level, MAX_EXITS, Measure, Op, Over, Profile};

/// Vitesse de pompe d'après le débit mesuré sous faible charge : 1 % de
/// commande donne 0,112 ml/s. Sert d'anticipation à la boucle de débit.
pub const PUMP_ML_S_PER_PCT: f32 = 0.112;

// Gains de la boucle de pression de la MPB015 (0,36 ml/tour, 25 tr/min par %),
// choisis au simulateur calé sur le banc du 1/12/2026 : galettes de 4 à
// 8 bar·s/ml, 250 à 400 ms entre une commande et son effet.
const PRESSURE_KP_PCT_PER_BAR: f32 = 6.0;
const PRESSURE_KI_PCT_PER_BAR_SECOND: f32 = 4.5;
// Terme dérivé sur la mesure, pendant la montée seulement : il anticipe le
// retard entre la commande et la pression, et s'éteint au premier sommet.
// Laissé en service sur le plateau, il entretenait une oscillation.
const PRESSURE_KD_PCT_PER_BAR_PER_SECOND: f32 = 0.75;
// Le terme dérivé ne sert que si la consigne dépasse la mesure d'au moins
// cet écart à l'entrée de la phase.
const DERIVATIVE_MIN_GAP_BAR: f32 = 1.0;
// La pente se prend sur deux intervalles de mesure (≈ 250 ms) ; au-delà de
// cette étendue, les mesures sont trop espacées pour une pente utile.
const SLOPE_MAX_SPAN_MS: u64 = 400;
// Une interruption prolongée ne doit pas provoquer un rattrapage d'intégrale
// brutal à la reprise.
const MAX_INTEGRATION_PERIOD_S: f32 = 0.4;

// Boucle de débit du Digmesa : anticipation `PUMP_ML_S_PER_PCT`, corrigée
// de la fuite interne de la pompe sous pression, plus un PI (temps
// d'intégrale 1 s). Le gain proportionnel vaut environ le tiers de
// l'inverse du gain de la pompe (8,9 %/(ml/s)). Avec le retard de la mesure
// (trois impulsions de 0,4 ml, 0,4 s à 3 ml/s, 1,2 s à 1 ml/s), l'intégrale
// de 1 s croise vers 0,35 rad/s et garde plus de 45° de marge. À 2 s, elle
// ne suivait pas une pré-infusion dont la pression monte : la commande
// gagnait 0,8 %/s quand la fuite en demandait davantage, et le débit restait
// à 2,2 ml/s pour 2,8 demandés.
const FLOW_KP_PCT_PER_ML_S: f32 = 3.0;
const FLOW_INTEGRAL_TIME_S: f32 = 1.0;
// Débit perdu par la fuite interne de la pompe, par bar, au-delà de celui
// que contient `PUMP_ML_S_PER_PCT` (mesuré sous 1 bar). Sur les plateaux à
// 9 bar de la MPB015, la commande donne 0,39 à 0,41 ml/s par bar de moins
// que la loi à faible charge ; en pré-infusion, vers 2 bar, plutôt 0,5. La
// valeur basse reste en deçà de la fuite réelle : l'anticipation ne pousse
// jamais plus que la pompe ne perd, l'intégrale fait le reste.
const PUMP_SLIP_ML_S_PER_BAR: f32 = 0.4;
// La correction d'intégrale ne dépasse pas ce pourcentage : l'anticipation
// porte l'essentiel de la commande.
const FLOW_INTEGRAL_MAX_PCT: f32 = 30.0;
const CAP_MARGIN_PCT: f32 = 5.0;
// Au démarrage de la pompe, et à l'entrée d'une phase qui change la consigne
// de débit, le Digmesa lit encore l'ancien débit pendant sa fenêtre
// d'impulsions et le temps que la pompe change de vitesse (1,2 s pour passer
// de 4,4 à 2,8 ml/s le 6/12/2026) : la correction attend, sur l'anticipation
// et l'intégrale acquise.
const FLOW_SETTLE_MS: u64 = 1000;
// Écart de commande sous lequel la boucle de consigne et celle de la limite
// sont à égalité. Une boucle non retenue copie la commande appliquée : sans
// cette marge, les arrondis du suivi les départagent au hasard, et la
// régulation affichée bascule d'un pas à l'autre sans que la pompe change.
const TIE_PCT: f32 = 0.01;

// Débit en tasse. Avant la première goutte, le Digmesa compte surtout l'eau
// qui remplit le haut du groupe et la galette, et ne dit rien du débit en
// tasse.
const FIRST_DROP_G: f32 = 0.3;
// Eau qui comprime le circuit, chaudière comprise, par bar de montée. Le
// Digmesa la compte en amont alors qu'elle n'atteint pas la galette : juste
// après la goutte, la pression monte encore de plusieurs bar/s.
const CIRCUIT_COMPLIANCE_ML_PER_BAR: f32 = 0.45;
// Temps de réponse de la boucle de débit en tasse. Le débit suit un
// changement de pompe en ≈ 1 s (compliance × résistance de la galette et de
// la fuite interne) et sa mesure arrive en retard d'une demi-fenêtre
// d'impulsions.
const CASCADE_TIME_CONSTANT_S: f32 = 2.0;
// Anticipation de la pente : une galette qui s'ouvre fait baisser la pression
// voulue en rampe, qu'un filtre du premier ordre suit avec un retard de
// τ × pente. La consigne apprend donc aussi la pente de la pression voulue,
// avec cette constante de temps (3 × τ, filtre amorti à ζ ≈ 0,87). Le prix
// est un creux sur un échelon, qui se résorbe en une quinzaine de secondes.
const CASCADE_RATE_TIME_CONSTANT_S: f32 = 6.0;
// Borne de la pente apprise : au-delà, un pic de débit à la goutte la
// lancerait vers le bas sans que la galette ait changé.
const CASCADE_MAX_RATE_BAR_S: f32 = 2.0;
// En dessous, la résistance P/Q se lit trop mal pour être suivie : la
// consigne remonte vers la limite.
const CASCADE_MIN_MEASURED_G_S: f32 = 0.3;
// Débit en tasse estimé par filtre complémentaire : la balance donne la
// valeur sur une fenêtre de 1,5 s, le Digmesa ce qui a changé depuis. Après
// la goutte, la galette absorbe encore : le Digmesa compte 2 à 4 fois le débit
// en tasse pendant 2 à 6 s, et pris seul il ferait croire à une galette très
// perméable. Les deux débits lents se lisent sur des cumuls (poids, volume,
// pression) : le bruit des gouttes et la résolution de 0,1 g s'y diluent.
const CUP_FLOW_WINDOW_MS: u64 = 1500;
const CUP_FLOW_MIN_WINDOW_MS: u64 = 1000;
const CUP_FLOW_ANCHOR_PERIOD_MS: u64 = 250;
const CUP_FLOW_ANCHORS: usize = (CUP_FLOW_WINDOW_MS / CUP_FLOW_ANCHOR_PERIOD_MS) as usize;

// La pression au repos, jusqu'à 1,44 bar, retombe pendant la première
// seconde : une condition `pressure >=` n'y est pas évaluée.
const PRESSURE_GUARD_MS: u64 = 1000;
// La pression arrive toutes les 100 ms : 150 ms de condition remplie exigent
// deux mesures consécutives, ce qui écarte un paquet isolé.
const PRESSURE_CONFIRM_MS: u64 = 150;

/// Réglages de la machine qui passent avant le profil.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EngineParams {
    /// Vitesse minimale de la pompe, en % : une commande plus basse est
    /// ramenée là. Seules `off` et une consigne de débit nulle arrêtent.
    pub pump_min_pct: f32,
    /// Plafond de pompe, en %.
    pub pump_max_pct: f32,
}

impl Default for EngineParams {
    fn default() -> Self {
        Self {
            pump_min_pct: 15.0,
            pump_max_pct: 60.0,
        }
    }
}

/// Mesures d'un pas.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Inputs {
    /// `None` : capteur invalide. Le moteur tient alors la pompe à son
    /// plancher sur les boucles de pression, et aucune condition de pression
    /// n'est remplie.
    pub pressure_bar: Option<f32>,
    /// Date de réception de `pressure_bar`, sur l'horloge de `tick` : elle
    /// distingue une nouvelle mesure d'une ancienne, pour la pente.
    pub pressure_sample_ms: u64,
    /// Débit du Digmesa sur les dernières impulsions, déjà borné par le
    /// temps écoulé depuis la dernière.
    pub pump_flow_ml_s: f32,
    /// Volume cumulé du Digmesa.
    pub pumped_ml: f32,
    /// Poids de la balance, g ; `None` si absente ou perdue. Sans poids, les
    /// conditions au poids ne sont pas remplies et le poids cible n'arrête
    /// rien.
    pub weight_g: Option<f32>,
}

/// Fin décidée par le moteur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineStop {
    /// La dernière phase est finie.
    PhasesDone,
    /// Poids ≥ poids cible − anticipation.
    TargetWeight,
}

/// Boucle qui tient la pompe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Regulation {
    /// Pompe arrêtée (`off`, consigne de débit nulle, ou moteur fini).
    #[default]
    Off,
    /// PI de pression sur la consigne de la phase.
    Pressure,
    /// PI de pression sur la limite d'une phase en débit.
    PressureLimit,
    /// Débit du Digmesa sur la consigne de la phase.
    PumpFlow,
    /// Débit du Digmesa sur la limite d'une phase en pression.
    PumpFlowLimit,
    /// Débit en tasse (consigne ou limite), par la cascade sur la pression.
    CupFlow,
}

impl Regulation {
    pub const fn text(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Pressure => "pressure",
            Self::PressureLimit => "pressure_limit",
            Self::PumpFlow => "pump_flow",
            Self::PumpFlowLimit => "pump_flow_limit",
            Self::CupFlow => "cup_flow",
        }
    }
}

/// Résultat d'un pas.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Outputs {
    /// Commande de pompe, %, non arrondie ; 0 arrête la pompe.
    pub pump_pct: f32,
    /// Phase en cours à la fin du pas (la dernière, si le moteur est fini).
    pub phase_index: usize,
    /// Le pas a changé de phase (ou entré dans la première).
    pub phase_changed: bool,
    pub done: Option<EngineStop>,
    pub regulation: Regulation,
    /// Consigne du PI de pression qui tient la pompe : la consigne ou la
    /// limite de la phase, ou la consigne déplacée par la cascade au débit
    /// en tasse. `None` quand la pression ne tient pas la pompe.
    pub pressure_setpoint_bar: Option<f32>,
    /// Consigne ou limite de débit de la phase, au point de la rampe.
    pub flow_setpoint_ml_s: Option<f32>,
    /// Débit en tasse estimé, g/s, en phase `ramp` ou `brew` quand
    /// l'estimation est calculable.
    pub cup_flow_g_s: Option<f32>,
}

#[derive(Debug, Clone, Copy)]
struct Ramp {
    from: f32,
    curve: Curve,
    over: Over,
    /// Strictement positive : une rampe sans longueur n'existe pas.
    length: f32,
}

/// Comment une boucle non retenue suit la commande appliquée.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Tracking {
    /// Elle reproduit la commande (consigne ou boucle à reprendre sans
    /// à-coup).
    #[default]
    Follow,
    /// Boucle de limite en débit : son intégrale la garde à moins de
    /// `CAP_MARGIN_PCT` au-dessus de la commande, de sorte que son
    /// anticipation reste entière tant qu'elle ne retient pas.
    Cap,
}

/// Paramètres d'un pas de boucle.
#[derive(Debug, Clone, Copy)]
struct Step {
    /// Termes qui ne dépendent pas de l'intégrale (proportionnel,
    /// anticipation, moins le dérivé).
    base: f32,
    error: f32,
    ki_per_s: f32,
    dt_s: f32,
    /// Intégrale à l'amorçage de la boucle.
    prime_integral: f32,
    pump_min: f32,
    pump_max: f32,
    integral_range: (f32, f32),
    tracking: Tracking,
}

/// Une boucle PI de commande de pompe, en pourcentage.
#[derive(Debug, Clone, Copy, Default)]
struct Loop {
    integral: f32,
    primed: bool,
    base: f32,
    integral_min: f32,
    integral_max: f32,
    tracking: Tracking,
}

impl Loop {
    /// Une étape : amorce l'intégrale la première fois, puis intègre sauf
    /// saturation (anti-emballement conditionnel). Rend la commande de la
    /// boucle.
    fn step(&mut self, s: Step) -> f32 {
        self.base = s.base;
        self.integral_min = s.integral_range.0;
        self.integral_max = s.integral_range.1;
        self.tracking = s.tracking;
        if !self.primed {
            self.integral = s
                .prime_integral
                .clamp(s.integral_range.0, s.integral_range.1);
            self.primed = true;
        }
        let candidate = self.integral + s.ki_per_s * s.error * s.dt_s;
        let candidate_output = s.base + candidate;
        let winds_up_high = candidate_output > s.pump_max && s.error > 0.0;
        let winds_up_low = candidate_output < s.pump_min && s.error < 0.0;
        if !winds_up_high && !winds_up_low {
            self.integral = candidate.clamp(s.integral_range.0, s.integral_range.1);
        }
        s.base + self.integral
    }

    /// La boucle n'est pas retenue : son intégrale suit la commande appliquée.
    fn track(&mut self, applied: f32) {
        if !self.primed {
            return;
        }
        let followed = match self.tracking {
            Tracking::Follow => applied - self.base,
            Tracking::Cap => self.integral.min(applied + CAP_MARGIN_PCT - self.base),
        };
        self.integral = followed.clamp(self.integral_min, self.integral_max);
    }

    fn release(&mut self) {
        self.primed = false;
    }
}

/// Moteur de phases.
#[derive(Debug, Clone)]
pub struct Engine {
    profile: Profile,
    params: EngineParams,
    stop_weight_g: Option<f32>,
    cycle_start_ms: u64,
    started: bool,
    done: Option<EngineStop>,
    now_ms: u64,

    // Mesures du pas.
    start_weight_g: Option<f32>,
    weight_valid: bool,
    weight_gain_g: f32,
    pressure_bar: Option<f32>,
    pumped_ml: f32,
    digmesa_ml_s: f32,
    drop_seen: bool,
    cup_flow_g_s: Option<f32>,
    pressure_slope_bar_s: f32,
    /// Deux dernières mesures de pression (date, bar), la plus récente en
    /// dernier, pour la pente.
    history: [(u64, f32); 2],
    history_len: u8,
    sample_seen_ms: Option<u64>,
    /// (date, poids, volume, pression) toutes les 250 ms sur 1,5 s, le plus
    /// récent en dernier.
    anchors: [(u64, f32, f32, f32); CUP_FLOW_ANCHORS],
    anchors_len: usize,

    // Phase en cours.
    index: usize,
    phase_start_ms: u64,
    entry_gain_g: f32,
    entry_pumped_ml: f32,
    mode: Control,
    /// Valeur visée de la consigne (bar en `Pressure`, ml/s en `Flow`).
    to: f32,
    /// L'autre grandeur, qui ne suit pas de rampe : limite de débit en
    /// `Pressure` (absente : aucune), limite de pression en `Flow` (jamais
    /// absente).
    limit: Option<f32>,
    ramp: Option<Ramp>,
    derivative_active: bool,
    derivative_rising: bool,
    pressure_since_ms: [Option<u64>; MAX_EXITS],

    // Régulation.
    pressure_loop: Loop,
    flow_loop: Loop,
    cascade_loop: Loop,
    cascade_live: bool,
    cascade_setpoint_bar: f32,
    cascade_rate_bar_s: f32,
    last_regulation_ms: u64,
    last_command_pct: f32,
    flow_settle_until_ms: u64,
}

impl Engine {
    /// Prépare le moteur au début des phases. La première phase s'engage au
    /// premier `tick`, avec ses mesures.
    pub fn new(profile: &Profile, params: EngineParams, now_ms: u64) -> Self {
        let stop_weight_g = profile
            .target_weight_g()
            .map(|target| target - profile.stop_lead_g);
        Self {
            profile: profile.clone(),
            params,
            stop_weight_g,
            cycle_start_ms: now_ms,
            started: false,
            done: None,
            now_ms,
            start_weight_g: None,
            weight_valid: false,
            weight_gain_g: 0.0,
            pressure_bar: None,
            pumped_ml: 0.0,
            digmesa_ml_s: 0.0,
            drop_seen: false,
            cup_flow_g_s: None,
            pressure_slope_bar_s: 0.0,
            history: [(0, 0.0); 2],
            history_len: 0,
            sample_seen_ms: None,
            anchors: [(0, 0.0, 0.0, 0.0); CUP_FLOW_ANCHORS],
            anchors_len: 0,
            index: 0,
            phase_start_ms: now_ms,
            entry_gain_g: 0.0,
            entry_pumped_ml: 0.0,
            mode: Control::Off,
            to: 0.0,
            limit: None,
            ramp: None,
            derivative_active: false,
            derivative_rising: false,
            pressure_since_ms: [None; MAX_EXITS],
            pressure_loop: Loop::default(),
            flow_loop: Loop::default(),
            cascade_loop: Loop::default(),
            cascade_live: false,
            cascade_setpoint_bar: 0.0,
            cascade_rate_bar_s: 0.0,
            last_regulation_ms: now_ms,
            last_command_pct: 0.0,
            flow_settle_until_ms: 0,
        }
    }

    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    pub fn phase_count(&self) -> usize {
        self.profile.phases.len()
    }

    /// Indice de la phase en cours (la dernière, une fois fini).
    pub fn phase(&self) -> usize {
        self.index
    }

    pub fn kind(&self) -> Kind {
        self.profile.phases[self.index].kind
    }

    pub fn done(&self) -> Option<EngineStop> {
        self.done
    }

    /// Poids cible du profil, g.
    pub fn target_weight_g(&self) -> Option<f32> {
        self.profile.target_weight_g()
    }

    /// Poids gagné depuis le départ qui arrête la pompe : poids cible moins
    /// anticipation.
    pub fn stop_weight_g(&self) -> Option<f32> {
        self.stop_weight_g
    }

    /// Temps depuis `Engine::new`, ms.
    pub fn elapsed_ms(&self, now_ms: u64) -> u32 {
        now_ms.saturating_sub(self.cycle_start_ms) as u32
    }

    /// Temps dans la phase en cours, ms.
    pub fn phase_elapsed_ms(&self, now_ms: u64) -> u32 {
        now_ms.saturating_sub(self.phase_start_ms) as u32
    }

    /// Poids gagné depuis le départ au dernier pas, g.
    pub fn weight_gain_g(&self) -> f32 {
        self.weight_gain_g
    }

    /// Débit en tasse estimé au dernier pas, g/s, en phase `ramp` ou `brew`.
    pub fn cup_flow_g_s(&self) -> Option<f32> {
        self.cup_flow_g_s
            .filter(|_| matches!(self.kind(), Kind::Ramp | Kind::Brew))
    }

    /// Avance d'un pas : met à jour les mesures, enchaîne les phases finies,
    /// puis régule la pompe. Aucune allocation.
    pub fn tick(&mut self, now_ms: u64, inputs: &Inputs) -> Outputs {
        self.now_ms = now_ms;
        if let Some(stop) = self.done {
            return self.finished_outputs(stop, false);
        }
        self.measure(now_ms, inputs);
        let mut changed = false;
        if !self.started {
            self.started = true;
            self.last_regulation_ms = now_ms;
            let start = self.cycle_start_ms;
            self.enter_phase(0, start, None);
            changed = true;
        }

        if let (Some(stop_weight), true) = (self.stop_weight_g, self.weight_valid)
            && self.weight_gain_g >= stop_weight
        {
            self.done = Some(EngineStop::TargetWeight);
            return self.finished_outputs(EngineStop::TargetWeight, changed);
        }

        while self.phase_finished(now_ms) {
            if self.index + 1 >= self.profile.phases.len() {
                self.done = Some(EngineStop::PhasesDone);
                return self.finished_outputs(EngineStop::PhasesDone, changed);
            }
            let previous = (self.mode, self.setpoint_now(now_ms));
            self.enter_phase(self.index + 1, now_ms, Some(previous));
            changed = true;
        }
        self.regulate(now_ms, changed)
    }

    fn finished_outputs(&mut self, stop: EngineStop, changed: bool) -> Outputs {
        self.last_command_pct = 0.0;
        self.pressure_loop.release();
        self.flow_loop.release();
        self.cascade_loop.release();
        Outputs {
            pump_pct: 0.0,
            phase_index: self.index,
            phase_changed: changed,
            done: Some(stop),
            regulation: Regulation::Off,
            pressure_setpoint_bar: None,
            flow_setpoint_ml_s: None,
            cup_flow_g_s: self.cup_flow_g_s(),
        }
    }

    // ----- Mesures -----

    fn measure(&mut self, now_ms: u64, inputs: &Inputs) {
        self.pressure_bar = inputs.pressure_bar;
        self.pumped_ml = inputs.pumped_ml;
        self.digmesa_ml_s = inputs.pump_flow_ml_s;
        match inputs.weight_g {
            Some(weight) => {
                let start = *self.start_weight_g.get_or_insert(weight);
                self.weight_gain_g = weight - start;
                self.weight_valid = true;
            }
            None => self.weight_valid = false,
        }
        if self.weight_valid && self.weight_gain_g >= FIRST_DROP_G {
            self.drop_seen = true;
        }

        if let Some(pressure) = inputs.pressure_bar
            && self.sample_seen_ms != Some(inputs.pressure_sample_ms)
        {
            self.sample_seen_ms = Some(inputs.pressure_sample_ms);
            if let Some(slope) = self.record_pressure(inputs.pressure_sample_ms, pressure) {
                self.pressure_slope_bar_s = slope;
                if slope > 0.0 {
                    self.derivative_rising = true;
                } else if self.derivative_rising {
                    // Premier sommet de la montée.
                    self.derivative_active = false;
                }
            }
        }

        self.record_anchor(now_ms, inputs);
        self.cup_flow_g_s = self.estimate_cup_flow(now_ms, inputs);
    }

    /// Range une mesure et rend la pente entre la plus ancienne des mesures
    /// gardées et celle-ci, ou `None` sans historique utile.
    fn record_pressure(&mut self, sample_ms: u64, pressure_bar: f32) -> Option<f32> {
        let slope = if self.history_len == 2 {
            let (oldest_ms, oldest_bar) = self.history[0];
            let span_ms = sample_ms.wrapping_sub(oldest_ms);
            (span_ms > 0 && span_ms <= SLOPE_MAX_SPAN_MS)
                .then(|| (pressure_bar - oldest_bar) / (span_ms as f32 / 1000.0))
        } else {
            None
        };
        if self.history_len == 2 {
            self.history[0] = self.history[1];
            self.history[1] = (sample_ms, pressure_bar);
        } else {
            self.history[usize::from(self.history_len)] = (sample_ms, pressure_bar);
            self.history_len += 1;
        }
        slope
    }

    fn record_anchor(&mut self, now_ms: u64, inputs: &Inputs) {
        let (Some(pressure), Some(_)) = (inputs.pressure_bar, inputs.weight_g) else {
            return;
        };
        let due = self.anchors_len == 0
            || now_ms.wrapping_sub(self.anchors[self.anchors_len - 1].0)
                >= CUP_FLOW_ANCHOR_PERIOD_MS;
        if !due {
            return;
        }
        let anchor = (now_ms, self.weight_gain_g, inputs.pumped_ml, pressure);
        if self.anchors_len == CUP_FLOW_ANCHORS {
            self.anchors.copy_within(1.., 0);
            self.anchors[CUP_FLOW_ANCHORS - 1] = anchor;
        } else {
            self.anchors[self.anchors_len] = anchor;
            self.anchors_len += 1;
        }
    }

    /// Débit en tasse, g/s : celui de la balance sur la fenêtre, plus l'écart
    /// entre le débit Digmesa courant et sa moyenne sur la même fenêtre, les
    /// deux corrigés de l'eau qui comprime le circuit. `None` tant que la
    /// fenêtre est trop courte ou qu'une mesure manque.
    fn estimate_cup_flow(&self, now_ms: u64, inputs: &Inputs) -> Option<f32> {
        let pressure = inputs.pressure_bar?;
        inputs.weight_g?;
        if self.anchors_len == 0 {
            return None;
        }
        let (t0, w0, v0, p0) = self.anchors[0];
        let span_ms = now_ms.wrapping_sub(t0);
        if span_ms < CUP_FLOW_MIN_WINDOW_MS {
            return None;
        }
        let span_s = span_ms as f32 / 1000.0;
        let compliance = CIRCUIT_COMPLIANCE_ML_PER_BAR;
        let scale_g_s = (self.weight_gain_g - w0) / span_s;
        let digmesa_mean_ml_s = (inputs.pumped_ml - v0 - compliance * (pressure - p0)) / span_s;
        let digmesa_now_ml_s = inputs.pump_flow_ml_s - compliance * self.pressure_slope_bar_s;
        Some((scale_g_s + digmesa_now_ml_s - digmesa_mean_ml_s).max(0.0))
    }

    /// Le débit en tasse remplace le Digmesa en `ramp` et `brew`, dès la
    /// première goutte et si l'estimation est calculable.
    fn cup_flow_in_use(&self, kind: Kind) -> Option<f32> {
        if matches!(kind, Kind::Ramp | Kind::Brew) && self.drop_seen {
            self.cup_flow_g_s
        } else {
            None
        }
    }

    /// Débit mesuré, ml/s, pour les conditions comme pour la régulation.
    fn flow_measure(&self, kind: Kind) -> f32 {
        self.cup_flow_in_use(kind).unwrap_or(self.digmesa_ml_s)
    }

    // ----- Phases -----

    /// Valeur de la consigne de la phase au point de la rampe.
    fn setpoint_now(&self, now_ms: u64) -> f32 {
        let Some(ramp) = self.ramp else {
            return self.to;
        };
        let advanced = match ramp.over {
            Over::Time => now_ms.saturating_sub(self.phase_start_ms) as f32 / 1000.0,
            Over::Weight => self.weight_gain_g - self.entry_gain_g,
            Over::Pumped => self.pumped_ml - self.entry_pumped_ml,
        };
        let t = (advanced / ramp.length).clamp(0.0, 1.0);
        ramp.from + (self.to - ramp.from) * shape(ramp.curve, t)
    }

    /// Entre dans une phase. `previous` : mode et consigne active de la
    /// phase précédente au moment du changement.
    fn enter_phase(&mut self, index: usize, now_ms: u64, previous: Option<(Control, f32)>) {
        let phase = &self.profile.phases[index];
        let kind = phase.kind;
        let control = phase.pump.control;
        let pressure_level = phase.pump.pressure_bar;
        let flow_level = phase.pump.flow_ml_s;
        let transition = phase
            .transition
            .as_ref()
            .map(|t| (t.curve, t.over, t.length, t.from_measured));
        let duration_s = phase.duration_s;
        let dose_g = self.profile.dose_g;
        // Premières conditions qui donnent une longueur à une rampe de
        // longueur 0.
        let mut weight_exit_g: Option<f32> = None;
        let mut pumped_exit_ml: Option<f32> = None;
        for exit in &phase.exits {
            if exit.op != Op::Gte {
                continue;
            }
            match exit.measure {
                Measure::Weight if weight_exit_g.is_none() => weight_exit_g = Some(exit.value),
                Measure::Ratio if weight_exit_g.is_none() => {
                    weight_exit_g = dose_g.map(|dose| exit.value * dose);
                }
                Measure::Pumped if pumped_exit_ml.is_none() => pumped_exit_ml = Some(exit.value),
                _ => {}
            }
        }

        let measured_pressure = self.pressure_bar;
        let measured_flow = self.flow_measure(kind);

        // Pression : consigne en `Pressure`, limite en `Flow`. Un capteur
        // invalide donne 0 pour une consigne « hold » et `OPV_LIMIT_BAR`
        // pour une limite « hold ».
        let pressure_value = |hold_fallback: f32| match pressure_level {
            Some(Level::Value(v)) => v.min(OPV_LIMIT_BAR),
            Some(Level::Hold) => measured_pressure
                .unwrap_or(hold_fallback)
                .min(OPV_LIMIT_BAR),
            None => OPV_LIMIT_BAR,
        };
        let (to, limit, measured) = match control {
            Control::Off => (0.0, None, None),
            Control::Pressure => {
                let limit = match flow_level {
                    Some(Level::Value(v)) => Some(v),
                    Some(Level::Hold) => Some(measured_flow),
                    None => None,
                };
                (pressure_value(0.0), limit, measured_pressure)
            }
            Control::Flow => {
                let to = match flow_level {
                    Some(Level::Value(v)) => v,
                    Some(Level::Hold) => measured_flow,
                    // Sans consigne, la pompe s'arrête plutôt que de courir
                    // sans limite.
                    None => 0.0,
                };
                (to, Some(pressure_value(OPV_LIMIT_BAR)), Some(measured_flow))
            }
        };

        let ramp = transition.and_then(|(curve, over, length, from_measured)| {
            let from = if from_measured {
                measured
            } else {
                match previous {
                    Some((mode, value)) if mode == control => Some(value),
                    _ => measured,
                }
            }
            .unwrap_or(to);
            let length = if length > 0.0 {
                length
            } else {
                match over {
                    Over::Time => duration_s,
                    Over::Weight => weight_exit_g.map_or(0.0, |w| w - self.weight_gain_g),
                    Over::Pumped => pumped_exit_ml.unwrap_or(0.0),
                }
            };
            (length > 0.0).then_some(Ramp {
                from,
                curve,
                over,
                length,
            })
        });

        let pressure_target = match control {
            Control::Pressure => Some(to),
            Control::Flow => limit,
            Control::Off => None,
        };
        self.derivative_active = match (pressure_target, measured_pressure) {
            (Some(target), Some(now)) => target > now + DERIVATIVE_MIN_GAP_BAR,
            _ => false,
        };
        self.derivative_rising = false;

        self.index = index;
        self.phase_start_ms = now_ms;
        self.entry_gain_g = self.weight_gain_g;
        self.entry_pumped_ml = self.pumped_ml;
        self.mode = control;
        self.to = to;
        self.limit = limit;
        self.ramp = ramp;
        self.pressure_since_ms = [None; MAX_EXITS];
    }

    /// La phase a atteint une de ses conditions ou sa durée.
    fn phase_finished(&mut self, now_ms: u64) -> bool {
        let phase = &self.profile.phases[self.index];
        let kind = phase.kind;
        let duration_s = phase.duration_s;
        let exit_count = phase.exits.len();
        let mut finished = now_ms.saturating_sub(self.phase_start_ms) as f32 / 1000.0 >= duration_s;
        // Toutes les conditions sont évaluées : la confirmation de pression
        // se suit même quand une autre condition finit la phase.
        for i in 0..exit_count {
            let exit = &self.profile.phases[self.index].exits[i];
            let (measure, op, value) = (exit.measure, exit.op, exit.value);
            let compare = |measured: f32| match op {
                Op::Gte => measured >= value,
                Op::Lte => measured <= value,
            };
            let met = match measure {
                Measure::Weight => self.weight_valid && compare(self.weight_gain_g),
                Measure::Ratio => match (self.weight_valid, self.profile.dose_g) {
                    (true, Some(dose)) => compare(self.weight_gain_g / dose),
                    _ => false,
                },
                Measure::Flow => compare(self.flow_measure(kind)),
                Measure::Pumped => compare(self.pumped_ml - self.entry_pumped_ml),
                Measure::Pressure => {
                    let guarded = op == Op::Gte
                        && now_ms.saturating_sub(self.cycle_start_ms) < PRESSURE_GUARD_MS;
                    let holds = !guarded && self.pressure_bar.is_some_and(compare);
                    if holds {
                        let since = *self.pressure_since_ms[i].get_or_insert(now_ms);
                        now_ms.saturating_sub(since) >= PRESSURE_CONFIRM_MS
                    } else {
                        self.pressure_since_ms[i] = None;
                        false
                    }
                }
            };
            finished |= met;
        }
        finished
    }

    // ----- Régulation -----

    fn stopped(&mut self, phase_changed: bool) -> Outputs {
        self.last_command_pct = 0.0;
        self.pressure_loop.release();
        self.flow_loop.release();
        self.cascade_loop.release();
        self.cascade_live = false;
        Outputs {
            pump_pct: 0.0,
            phase_index: self.index,
            phase_changed,
            done: None,
            regulation: Regulation::Off,
            pressure_setpoint_bar: None,
            flow_setpoint_ml_s: (self.mode == Control::Flow).then_some(0.0),
            cup_flow_g_s: self.cup_flow_g_s(),
        }
    }

    /// Commande de pompe : minimum de la boucle de consigne et de la boucle
    /// de limite. Capteur de pression invalide : les boucles de pression
    /// rendent la commande plancher et le minimum la retient, ce qui borne la
    /// pression en l'absence de mesure ; leur intégrale ne bouge pas.
    fn regulate(&mut self, now_ms: u64, phase_changed: bool) -> Outputs {
        let kind = self.kind();
        let setpoint = self.setpoint_now(now_ms);
        let (pressure_sp, flow_sp) = match self.mode {
            Control::Off => return self.stopped(phase_changed),
            Control::Pressure => (setpoint, self.limit),
            Control::Flow => {
                if setpoint <= 0.0 {
                    return self.stopped(phase_changed);
                }
                (self.limit.unwrap_or(OPV_LIMIT_BAR), Some(setpoint))
            }
        };
        let pressure_sp = pressure_sp.clamp(0.0, OPV_LIMIT_BAR);

        let lo = self.params.pump_min_pct;
        let hi = self.params.pump_max_pct.max(lo);
        let dt_s = (now_ms.saturating_sub(self.last_regulation_ms) as f32 / 1000.0)
            .min(MAX_INTEGRATION_PERIOD_S);
        self.last_regulation_ms = now_ms;
        let prime_to = self.last_command_pct.max(lo);
        let derivative_pct = if self.derivative_active {
            PRESSURE_KD_PCT_PER_BAR_PER_SECOND * self.pressure_slope_bar_s
        } else {
            0.0
        };
        let pressure = self.pressure_bar;

        // Boucle de débit : Digmesa, ou cascade sur la pression en tasse. Elle
        // se calcule la première, pour amorcer la boucle de pression de
        // limite sur sa commande.
        let flow_is_setpoint = self.mode == Control::Flow;
        let cup_flow = self.cup_flow_in_use(kind);
        let mut cascade_setpoint = None;
        let flow_out = match (flow_sp, cup_flow) {
            (None, _) => {
                self.flow_loop.release();
                self.cascade_loop.release();
                self.cascade_live = false;
                None
            }
            (Some(target), None) => {
                self.cascade_loop.release();
                self.cascade_live = false;
                // Pompe arrêtée jusque-là : la boucle part de l'anticipation,
                // sans intégrale, et ignore le débit mesuré pendant la
                // fenêtre du Digmesa, qui ne l'a pas encore vue démarrer. À
                // l'entrée d'une phase, le Digmesa lit encore le débit de la
                // phase précédente : même attente, intégrale gardée.
                let from_standstill = !self.flow_loop.primed && self.last_command_pct <= 0.0;
                if from_standstill || phase_changed {
                    self.flow_settle_until_ms = now_ms + FLOW_SETTLE_MS;
                }
                let error = if now_ms < self.flow_settle_until_ms {
                    0.0
                } else {
                    target - self.digmesa_ml_s
                };
                // Sans mesure de pression, l'anticipation ne compte pas de
                // fuite : la pompe reste au plus bas des deux.
                let slip_ml_s = pressure.map_or(0.0, |p| PUMP_SLIP_ML_S_PER_BAR * p.max(0.0));
                // Une boucle de débit qui apparaît pompe en marche part aussi
                // de l'anticipation : si elle est la plus basse, elle retient
                // la commande tout de suite.
                Some(self.flow_loop.step(Step {
                    base: (target + slip_ml_s) / PUMP_ML_S_PER_PCT + FLOW_KP_PCT_PER_ML_S * error,
                    error,
                    ki_per_s: FLOW_KP_PCT_PER_ML_S / FLOW_INTEGRAL_TIME_S,
                    dt_s,
                    prime_integral: 0.0,
                    pump_min: lo,
                    pump_max: hi,
                    integral_range: (-FLOW_INTEGRAL_MAX_PCT, FLOW_INTEGRAL_MAX_PCT),
                    tracking: if flow_is_setpoint {
                        Tracking::Follow
                    } else {
                        Tracking::Cap
                    },
                }))
            }
            (Some(target), Some(cup_g_s)) => {
                self.flow_loop.release();
                if let Some(measured) = pressure {
                    self.update_cascade(measured, cup_g_s, target, pressure_sp, dt_s);
                }
                cascade_setpoint = Some(self.cascade_setpoint_bar);
                Some(Self::pressure_step(
                    &mut self.cascade_loop,
                    self.cascade_setpoint_bar,
                    pressure,
                    derivative_pct,
                    dt_s,
                    (prime_to, lo, hi),
                    flow_is_setpoint,
                ))
            }
        };

        // Boucle de pression : consigne en `Pressure`, limite en `Flow` ;
        // amorcée sur la commande de la boucle de débit, pour ne pas la
        // retenir au démarrage.
        let pressure_prime = match (self.mode, flow_out) {
            (Control::Flow, Some(f)) => f.max(lo).min(hi),
            _ => prime_to,
        };
        let pressure_out = Self::pressure_step(
            &mut self.pressure_loop,
            pressure_sp,
            pressure,
            derivative_pct,
            dt_s,
            (pressure_prime, lo, hi),
            !flow_is_setpoint,
        );

        // À égalité, à `TIE_PCT` près, la boucle de consigne garde la main.
        let flow_retained = flow_out.is_some_and(|f| {
            if self.mode == Control::Flow {
                f <= pressure_out + TIE_PCT
            } else {
                f < pressure_out - TIE_PCT
            }
        });
        let unclamped = match flow_out {
            Some(f) if flow_retained => f,
            _ => pressure_out,
        };
        let applied = unclamped.max(lo).min(hi);
        // Les boucles non retenues suivent la commande appliquée.
        if flow_retained {
            if pressure.is_some() {
                self.pressure_loop.track(applied);
            }
        } else if flow_out.is_some() {
            if cup_flow.is_some() {
                if pressure.is_some() {
                    self.cascade_loop.track(applied);
                }
            } else {
                self.flow_loop.track(applied);
            }
        }
        self.last_command_pct = applied;

        let regulation = match (flow_retained, self.mode, cup_flow.is_some()) {
            (true, _, true) => Regulation::CupFlow,
            (true, Control::Flow, false) => Regulation::PumpFlow,
            (true, _, false) => Regulation::PumpFlowLimit,
            (false, Control::Flow, _) => Regulation::PressureLimit,
            (false, _, _) => Regulation::Pressure,
        };
        let pressure_setpoint_bar = match regulation {
            Regulation::CupFlow => cascade_setpoint,
            Regulation::Pressure | Regulation::PressureLimit => Some(pressure_sp),
            _ => None,
        };
        Outputs {
            pump_pct: applied,
            phase_index: self.index,
            phase_changed,
            done: None,
            regulation,
            pressure_setpoint_bar,
            flow_setpoint_ml_s: flow_sp,
            cup_flow_g_s: self.cup_flow_g_s(),
        }
    }

    /// PI de pression. `prime` : (commande d'amorçage, plancher, plafond). Une
    /// boucle de limite garde son intégrale au-dessus du plancher : elle ne
    /// retient qu'à moins de (commande − plancher) / Kp de la limite, où sa
    /// bande proportionnelle ramène la pompe vers le plancher, sans dépasser.
    fn pressure_step(
        pi: &mut Loop,
        setpoint_bar: f32,
        pressure: Option<f32>,
        derivative_pct: f32,
        dt_s: f32,
        prime: (f32, f32, f32),
        is_setpoint: bool,
    ) -> f32 {
        let (prime_to, lo, hi) = prime;
        let Some(measured) = pressure else {
            return lo;
        };
        let error = setpoint_bar - measured;
        let base = PRESSURE_KP_PCT_PER_BAR * error - derivative_pct;
        let integral_range = if is_setpoint { (-hi, hi) } else { (lo, hi) };
        pi.step(Step {
            base,
            error,
            ki_per_s: PRESSURE_KI_PCT_PER_BAR_SECOND,
            dt_s,
            prime_integral: prime_to - base,
            pump_min: lo,
            pump_max: hi,
            integral_range,
            tracking: Tracking::Follow,
        })
    }

    /// Déplace la consigne du PI de pression vers résistance × débit visé, la
    /// résistance étant lue comme pression / débit en tasse. Au passage du
    /// Digmesa à la tasse, elle part de la pression mesurée.
    fn update_cascade(
        &mut self,
        pressure_bar: f32,
        cup_g_s: f32,
        flow_target_ml_s: f32,
        ceiling_bar: f32,
        dt_s: f32,
    ) {
        if !self.cascade_live {
            self.cascade_live = true;
            self.cascade_setpoint_bar = pressure_bar.min(ceiling_bar);
            self.cascade_rate_bar_s = 0.0;
            return;
        }
        // Une galette qui ne coule presque plus remonte vers la limite.
        let wanted_bar = if cup_g_s < CASCADE_MIN_MEASURED_G_S {
            ceiling_bar
        } else {
            (pressure_bar / cup_g_s * flow_target_ml_s).clamp(0.0, ceiling_bar)
        };
        // Filtre du second ordre : la consigne suit la pression voulue avec
        // la constante de temps τ, plus la pente apprise, qui annule le
        // retard sur une rampe.
        let error_bar = wanted_bar - self.cascade_setpoint_bar;
        self.cascade_rate_bar_s = (self.cascade_rate_bar_s
            + error_bar * dt_s / (CASCADE_TIME_CONSTANT_S * CASCADE_RATE_TIME_CONSTANT_S))
            .clamp(-CASCADE_MAX_RATE_BAR_S, CASCADE_MAX_RATE_BAR_S);
        let gain = (dt_s / CASCADE_TIME_CONSTANT_S).min(1.0);
        self.cascade_setpoint_bar =
            (self.cascade_setpoint_bar + error_bar * gain + self.cascade_rate_bar_s * dt_s)
                .clamp(0.0, ceiling_bar);
        // Consigne en butée : la pente qui l'y pousse ne s'accumule pas.
        let at_floor = self.cascade_setpoint_bar <= 0.0 && self.cascade_rate_bar_s < 0.0;
        let at_ceiling = self.cascade_setpoint_bar >= ceiling_bar && self.cascade_rate_bar_s > 0.0;
        if at_floor || at_ceiling {
            self.cascade_rate_bar_s = 0.0;
        }
    }
}

/// Courbe d'une transition, avancement `t` de 0 à 1.
fn shape(curve: Curve, t: f32) -> f32 {
    match curve {
        Curve::Linear => t,
        Curve::EaseIn => t * t,
        Curve::EaseOut => 1.0 - (1.0 - t) * (1.0 - t),
        Curve::EaseInOut => {
            if t < 0.5 {
                2.0 * t * t
            } else {
                1.0 - 2.0 * (1.0 - t) * (1.0 - t)
            }
        }
    }
}
