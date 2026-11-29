//! Logique pure du cycle café : précharge thermique, remplissage,
//! pré-infusion, infusion régulée en pression (ou au débit, une fois la
//! première goutte vue et la pression montée près du plafond) et purge.
//! Aucune dépendance au bus ni à l'horloge : le temps est un argument.

use crate::config::{MINIMUM_BREW_PUMP_PCT, PreinfusionMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum State {
    #[default]
    Idle,
    ThermalPreheat,
    Filling,
    Preinfusion,
    Brew,
    Finished,
    Purge,
}

/// Régulation qui tient la pompe pendant l'infusion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Regulation {
    /// Hors infusion.
    #[default]
    None,
    /// Rampe de démarrage, ou pompe au plafond avant que le PI prenne la main.
    Ramp,
    /// PI de pression, consigne au plafond.
    Pressure,
    /// Régulation au débit : elle déplace la consigne du PI.
    Flow,
    /// Régulation au débit retenue par le plancher de la consigne.
    FlowFloor,
}

impl Regulation {
    pub const fn text(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Ramp => "ramp",
            Self::Pressure => "pressure",
            Self::Flow => "flow",
            Self::FlowFloor => "flow_floor",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum StopReason {
    #[default]
    None = 0,
    TargetTime = 1,
    TargetWeight = 2,
    Manual = 3,
    ScaleLost = 4,
    PurgeReleased = 5,
    PurgeTimeout = 6,
}

/// Réglages utiles au cycle (sous-ensemble de [`crate::config::Config`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Config {
    pub target_weight_g: f32,
    pub target_time_s: u16,
    pub target_pressure_bar: f32,
    pub brew_preheat_time_s: f32,
    pub filling_time_s: u16,
    pub filling_pressure_bar: f32,
    pub filling_pump_pct: u8,
    pub preinfusion_mode: PreinfusionMode,
    pub preinfusion_time_s: u16,
    pub preinfusion_pump_pct: u8,
    pub stop_lead_g: f32,
    /// Débit visé en tasse après la première goutte, g/s ; 0 : régulation à
    /// `target_pressure_bar` seule.
    pub target_flow_g_s: f32,
    pub brew_pump_pct: u8,
    pub purge_pump_pct: u8,
    pub purge_max_s: u16,
}

impl From<&crate::config::Config> for Config {
    fn from(c: &crate::config::Config) -> Self {
        Self {
            target_weight_g: c.target_weight_g,
            target_time_s: c.target_time_s,
            target_pressure_bar: c.target_pressure_bar,
            brew_preheat_time_s: c.brew_preheat_time_s,
            filling_time_s: c.filling_time_s,
            filling_pressure_bar: c.filling_pressure_bar,
            filling_pump_pct: c.filling_pump_pct,
            preinfusion_mode: c.preinfusion_mode,
            preinfusion_time_s: c.preinfusion_time_s,
            preinfusion_pump_pct: c.preinfusion_pump_pct,
            stop_lead_g: c.stop_lead_g,
            target_flow_g_s: c.target_flow_g_s,
            brew_pump_pct: c.brew_pump_pct,
            purge_pump_pct: c.purge_pump_pct,
            purge_max_s: c.purge_max_s,
        }
    }
}

/// Mesures lues à chaque pas.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Input {
    pub weight_g: f32,
    /// Poids lissé pour la fin de pré-infusion sur la goutte : moyenne
    /// glissante de la cellule. `None` (balance Acaia) lit `weight_g`.
    pub drop_weight_g: Option<f32>,
    pub scale_present: bool,
    pub pressure_bar: f32,
    pub pressure_valid: bool,
    /// Date de réception de `pressure_bar`, sur l'horloge de `tick`. Le PI
    /// d'infusion calcule une commande à chaque nouvelle mesure, et la pente
    /// se lit entre ces dates.
    pub pressure_sample_ms: u64,
    /// Débit du Digmesa sur les dernières impulsions, déjà borné par le
    /// temps écoulé depuis la dernière : une impulsion qui tarde fait baisser
    /// la lecture sans l'attendre.
    pub flow_ml_s: f32,
    pub flow_valid: bool,
    /// Volume cumulé du Digmesa, pour le rapport tasse / amont.
    pub volume_ml: f32,
}

impl Input {
    fn drop_weight(&self) -> f32 {
        self.drop_weight_g.unwrap_or(self.weight_g)
    }
}

/// Commande de pompe et durée de validité (bail) à envoyer en SET.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Output {
    pub pump_pct: u8,
    pub ttl_ms: u16,
}

const LEASE_MS: u16 = 500;
const SCALE_BACKWARDS_G: f32 = 5.0;
const FILLING_PRESSURE_GUARD_MS: u64 = 1000;
// La pression arrive toutes les 100 ms et `tick` tourne toutes les 50 ms :
// 150 ms au-dessus du seuil exigent deux mesures consécutives, ce qui écarte
// un paquet isolé.
const FILLING_PRESSURE_CONFIRM_MS: u64 = 150;
// Transition hydraulique douce après la pré-infusion. La période des pas est
// adaptée à l'écart afin que la montée complète dure environ 2,5 s.
const BREW_RAMP_STEP_PCT: u8 = 5;
const BREW_RAMP_DURATION_MS: u64 = 2500;
// Au-delà, une indisponibilité prolongée ne doit pas provoquer un rattrapage
// d'intégrale brutal quand la pression réapparaît.
const BREW_PRESSURE_MAX_INTEGRATION_PERIOD_MS: u64 = 400;
// Le PI prend la main aux 2/3 de la consigne : 6 bar pour 9 bar. Une marge
// fixe de 3 bar l'activerait à 2 bar pour une consigne de 5 bar, en pleine
// montée.
const BREW_PRESSURE_ACTIVATION_FRACTION: f32 = 2.0 / 3.0;
// Réglage initial tiré de la première capture réelle : autour de 9 bar, le
// point de fonctionnement est proche de 70 %, avec 300 à 400 ms de retard.
const BREW_PRESSURE_KP_PCT_PER_BAR: f32 = 15.0;
const BREW_PRESSURE_KI_PCT_PER_BAR_SECOND: f32 = 3.0;
// Terme dérivé sur la mesure, pendant la montée seulement : la pompe à
// engrenage monte de 6 à 9 bar à près de 7 bar/s sur une galette serrée, et
// il passe 0,25 à 0,4 s entre une commande et son effet sur la pression ;
// sans anticipation, la pression dépasse la cible de près de 1 bar. Il
// s'éteint au premier sommet de pression (pente nulle ou négative) et ne
// revient plus de l'infusion. Laissé en service sur le plateau avec
// Kd = 7,5, il entretenait une oscillation de 7,3 à 9,7 bar (période
// 0,8 s), la commande battant de 10 à 100 %. Avec un modèle pompe + galette
// calé sur ces deux comportements, Kd = 3 ramène le pic d'une galette serrée
// vers 8,9 à 9,3 bar ; à 7,5, la pression cale avant la cible puis dépasse.
const BREW_PRESSURE_KD_PCT_PER_BAR_PER_SECOND: f32 = 3.0;
// La pente se prend sur deux intervalles de mesure (≈ 250 ms) pour lisser le
// bruit ; au-delà de cette étendue, les mesures sont trop espacées pour une
// pente utile.
const BREW_PRESSURE_SLOPE_MAX_SPAN_MS: u64 = 400;
// Régulation au débit, en cascade : elle déplace la consigne du PI de
// pression entre le plancher (FLOW_MIN_PRESSURE_FRACTION du plafond) et
// `target_pressure_bar`, qui reste le plafond. Elle attend la première
// goutte : avant, le Digmesa compte surtout l'eau qui remplit le haut du
// groupe et la galette, et ne dit rien du débit en tasse.
const FIRST_DROP_G: f32 = 0.3;
// Eau qui comprime le circuit, chaudière comprise, par bar de montée. Le
// Digmesa la compte en amont alors qu'elle n'atteint pas la galette : juste
// après la goutte, la pression monte encore de plusieurs bar/s.
const CIRCUIT_COMPLIANCE_ML_PER_BAR: f32 = 0.45;
// Temps de réponse de la boucle de débit. Le débit suit un changement de
// pompe en ≈ 1 s (compliance × résistance de la galette et de la fuite
// interne) et sa mesure arrive en retard d'une demi-fenêtre d'impulsions.
const FLOW_CONTROL_TIME_CONSTANT_S: f32 = 2.0;
// Anticipation de la pente : une galette qui s'ouvre fait baisser la pression
// voulue en rampe (8 à 3 bar en 8 s le 20/11 à 14 h 27), qu'un filtre du
// premier ordre suit avec un retard de τ × pente, ≈ 0,8 bar. La consigne
// apprend donc aussi la pente de la pression voulue, avec cette constante de
// temps : à 6 s (3 × τ), le filtre est amorti à ζ ≈ 0,87. Le prix est un
// creux sur un échelon : de 9 bar vers 5,9 bar à la goutte, la consigne
// descend 0,5 bar trop bas et ne revient qu'en ≈ 16 s (0,65 bar à 4 s).
// Sur les douze infusions à la pompe à engrenage rejouées en simulation à
// 1,25 g/s, avec la fenêtre de débit de 1,5 s, l'écart au débit visé passe de
// 0,16 à 0,13 g/s, et de 0,56 à 0,22 g/s sur celle du 20/11 à 14 h 27 ;
// réduire τ seul n'y gagnait rien et bruitait la pompe. N'apprendre la pente
// que près de la pression voulue supprimait le creux, mais aussi le gain.
const FLOW_SETPOINT_RATE_TIME_CONSTANT_S: f32 = 6.0;
// Borne de la pente apprise : au-delà, un pic de débit à la goutte la
// lancerait vers le bas sans que la galette ait changé.
const FLOW_SETPOINT_MAX_RATE_BAR_S: f32 = 2.0;
// La galette tassée se comprime sous la pression et perd sa résistance quand
// la pression baisse. En pression seule vers 8,8 bar, la résistance reste
// stable du début à la fin de l'infusion ; le 24/11, à 1,40 g/s, la consigne
// est descendue de 7 à 4,4 bar et la résistance de 4,4 à 3,3 bar·s/g. La
// régulation au débit ne prend donc la main qu'une fois la pression montée à
// 90 % du plafond (8,1 bar pour 9 bar), pour que la galette passe d'abord
// par la compaction ; une galette qui n'y arrive pas reste en pression seule.
const FLOW_CONTROL_ACTIVATION_FRACTION: f32 = 0.9;
// Plancher de la consigne au débit, en fraction du plafond : 6 bar pour
// 9 bar. Le même rapport que l'activation du PI, pour qu'un profil à
// plafond bas garde la même marge.
const FLOW_MIN_PRESSURE_FRACTION: f32 = 2.0 / 3.0;
// En dessous, la résistance P/Q se lit trop mal pour être suivie.
const FLOW_MIN_MEASURED_G_S: f32 = 0.3;
// Débit en tasse estimé par filtre complémentaire : la balance donne la
// valeur sur une fenêtre de 2 s, le Digmesa ce qui a changé depuis. Après la
// goutte, la galette absorbe encore : le Digmesa compte 2 à 4 fois le débit
// en tasse pendant 2 à 6 s (17 et 18/11), et jusqu'à la fin quand elle reste
// mal mouillée (0,64 g/ml le 16/11). Pris seul, il ferait croire à une galette
// très perméable et effondrerait la consigne. Les deux débits lents se lisent
// sur des cumuls (poids, volume, pression) : le bruit des gouttes et la
// résolution de 0,1 g s'y diluent. Une fenêtre de 1,5 s plutôt que 2 s
// raccourcit le retard de la mesure et réduit le dépassement simulé du
// plafond de +0,40 à +0,17 bar.
const CUP_FLOW_WINDOW_MS: u64 = 1500;
const CUP_FLOW_MIN_WINDOW_MS: u64 = 1000;
const CUP_FLOW_ANCHOR_PERIOD_MS: u64 = 250;
const CUP_FLOW_ANCHORS: usize = (CUP_FLOW_WINDOW_MS / CUP_FLOW_ANCHOR_PERIOD_MS) as usize;

/// Machine d'état du cycle.
#[derive(Debug, Clone)]
pub struct Machine {
    state: State,
    stop_reason: StopReason,
    config: Config,
    started_ms: u64,
    phase_started_ms: u64,
    finished_ms: u64,
    /// Durée de la purge en cours, au bout de laquelle la pompe s'arrête.
    purge_duration_ms: u64,
    starting_weight_g: f32,
    weight_goal: bool,
    effective_preinfusion_mode: PreinfusionMode,
    preinfusion_start_weight_g: f32,
    filling_pressure_since_ms: u64,
    preinfusion_scale_armed: bool,
    brew_pump_pct: u8,
    brew_ramp_start_pct: u8,
    brew_ramp_step_period_ms: u16,
    brew_ramp_active: bool,
    brew_pressure_control_active: bool,
    brew_pressure_integral_pct: f32,
    last_brew_pressure_control_ms: u64,
    /// Deux dernières mesures de pression (date, bar), la plus récente en
    /// dernier, pour la pente du terme dérivé.
    brew_pressure_history: [(u64, f32); 2],
    brew_pressure_history_len: u8,
    /// Terme dérivé en service : de l'entrée en infusion jusqu'au premier
    /// sommet de pression une fois le PI actif.
    brew_pressure_derivative_active: bool,
    /// Date de la dernière mesure prise en compte par le PI.
    last_brew_pressure_sample_ms: u64,
    /// Consigne courante du PI de pression : `target_pressure_bar`, ou moins
    /// quand la régulation au débit la déplace.
    pressure_setpoint_bar: f32,
    /// Pente apprise de la pression voulue par la régulation au débit, bar/s.
    pressure_setpoint_rate_bar_s: f32,
    /// Première goutte vue (0 : pas encore), date sur l'horloge de `tick`.
    first_drop_ms: u64,
    /// La régulation au débit a pris la main ; elle la garde jusqu'à la fin
    /// de l'infusion, même si la pression redescend sous le seuil.
    flow_control_started: bool,
    /// Débit en tasse estimé au dernier pas, g/s ; `None` tant que la
    /// fenêtre est trop courte ou que les mesures manquent.
    cup_flow_estimate_g_s: Option<f32>,
    /// Dernière pente de pression connue, bar/s, pour la compliance.
    pressure_slope_bar_s: f32,
    last_flow_control_ms: u64,
    /// (date, poids, volume, pression) toutes les 250 ms sur 1,5 s pendant
    /// l'infusion, le plus récent en dernier.
    cup_flow_anchors: [(u64, f32, f32, f32); CUP_FLOW_ANCHORS],
    cup_flow_anchor_len: usize,
}

impl Default for Machine {
    fn default() -> Self {
        Self::new()
    }
}

impl Machine {
    pub fn new() -> Self {
        Self {
            state: State::Idle,
            stop_reason: StopReason::None,
            config: (&crate::config::Config::default()).into(),
            started_ms: 0,
            phase_started_ms: 0,
            finished_ms: 0,
            purge_duration_ms: 0,
            starting_weight_g: 0.0,
            weight_goal: false,
            effective_preinfusion_mode: PreinfusionMode::NONE,
            preinfusion_start_weight_g: 0.0,
            filling_pressure_since_ms: 0,
            preinfusion_scale_armed: false,
            brew_pump_pct: 0,
            brew_ramp_start_pct: 0,
            brew_ramp_step_period_ms: 0,
            brew_ramp_active: false,
            brew_pressure_control_active: false,
            brew_pressure_integral_pct: 0.0,
            last_brew_pressure_control_ms: 0,
            brew_pressure_history: [(0, 0.0); 2],
            brew_pressure_history_len: 0,
            brew_pressure_derivative_active: false,
            last_brew_pressure_sample_ms: 0,
            pressure_setpoint_bar: 0.0,
            pressure_setpoint_rate_bar_s: 0.0,
            first_drop_ms: 0,
            flow_control_started: false,
            cup_flow_estimate_g_s: None,
            pressure_slope_bar_s: 0.0,
            last_flow_control_ms: 0,
            cup_flow_anchors: [(0, 0.0, 0.0, 0.0); CUP_FLOW_ANCHORS],
            cup_flow_anchor_len: 0,
        }
    }

    pub fn state(&self) -> State {
        self.state
    }

    pub fn stop_reason(&self) -> StopReason {
        self.stop_reason
    }

    pub fn active(&self) -> bool {
        matches!(
            self.state,
            State::ThermalPreheat
                | State::Filling
                | State::Preinfusion
                | State::Brew
                | State::Purge
        )
    }

    pub fn weight_goal(&self) -> bool {
        self.weight_goal
    }

    pub fn starting_weight_g(&self) -> f32 {
        self.starting_weight_g
    }

    /// Poids en tasse, compté depuis le début du cycle, qui arrête la pompe.
    pub fn stop_weight_g(&self) -> f32 {
        self.config.target_weight_g - self.config.stop_lead_g
    }

    /// Consigne du PI de pression pendant l'infusion, 0 en dehors.
    pub fn pressure_setpoint_bar(&self) -> f32 {
        if self.state == State::Brew {
            self.pressure_setpoint_bar
        } else {
            0.0
        }
    }

    /// La régulation au débit tient la consigne de pression : réglée, et
    /// démarrée pendant l'infusion (première goutte vue et pression montée
    /// à 90 % du plafond).
    pub fn flow_control_active(&self) -> bool {
        self.state == State::Brew && self.flow_control_enabled() && self.flow_control_started
    }

    /// Régulation qui tient la pompe en ce moment.
    pub fn regulation(&self) -> Regulation {
        if self.state != State::Brew {
            Regulation::None
        } else if self.flow_control_active() {
            if self.pressure_setpoint_bar <= self.flow_floor_bar() {
                Regulation::FlowFloor
            } else {
                Regulation::Flow
            }
        } else if self.brew_pressure_control_active {
            Regulation::Pressure
        } else {
            Regulation::Ramp
        }
    }

    /// Débit en tasse estimé par la régulation au débit, g/s ; `None` hors
    /// infusion, sans régulation au débit réglée, ou tant que l'estimation
    /// n'est pas calculable.
    pub fn cup_flow_g_s(&self) -> Option<f32> {
        if self.state == State::Brew {
            self.cup_flow_estimate_g_s
        } else {
            None
        }
    }

    fn flow_floor_bar(&self) -> f32 {
        self.config.target_pressure_bar * FLOW_MIN_PRESSURE_FRACTION
    }

    fn flow_control_enabled(&self) -> bool {
        self.config.target_flow_g_s > 0.0 && self.weight_goal
    }

    pub fn target_time_s(&self) -> u16 {
        self.config.target_time_s
    }

    pub fn elapsed_ms(&self, now_ms: u64) -> u32 {
        let now_ms = if self.state == State::Finished {
            self.finished_ms
        } else {
            now_ms
        };
        if self.started_ms == 0 || now_ms < self.started_ms {
            0
        } else {
            (now_ms - self.started_ms) as u32
        }
    }

    pub fn phase_elapsed_ms(&self, now_ms: u64) -> u32 {
        if self.phase_started_ms == 0 || now_ms < self.phase_started_ms {
            0
        } else {
            (now_ms - self.phase_started_ms) as u32
        }
    }

    /// Démarre une infusion ; `false` si un cycle est déjà actif.
    pub fn start(&mut self, now_ms: u64, config: &Config, input: &Input) -> bool {
        if self.active() {
            return false;
        }
        self.config = *config;
        self.phase_started_ms = now_ms;
        self.started_ms = if self.config.brew_preheat_time_s > 0.0 {
            0
        } else {
            now_ms
        };
        self.finished_ms = 0;
        self.starting_weight_g = input.weight_g;
        self.filling_pressure_since_ms = 0;
        self.weight_goal = input.scale_present;
        self.effective_preinfusion_mode = self.config.preinfusion_mode;
        self.preinfusion_scale_armed =
            self.effective_preinfusion_mode.has(PreinfusionMode::WEIGHT) && input.scale_present;
        if !self.preinfusion_scale_armed {
            self.effective_preinfusion_mode =
                PreinfusionMode(self.effective_preinfusion_mode.0 & !PreinfusionMode::WEIGHT.0);
        }
        self.stop_reason = StopReason::None;
        self.state = if self.config.brew_preheat_time_s > 0.0 {
            State::ThermalPreheat
        } else {
            State::Filling
        };
        true
    }

    /// Arrêt manuel d'une infusion (pas d'une purge).
    pub fn stop(&mut self, now_ms: u64) -> bool {
        if !self.active() || self.state == State::Purge {
            return false;
        }
        self.finish(StopReason::Manual, now_ms);
        true
    }

    /// Démarre une purge qui s'arrête seule après `duration_ms`, sauf
    /// relâchement plus tôt ; `true` aussi si une purge est déjà en cours.
    pub fn purge_press(&mut self, now_ms: u64, config: &Config, duration_ms: u32) -> bool {
        if self.active() {
            return self.state == State::Purge;
        }
        self.config = *config;
        self.purge_duration_ms = u64::from(duration_ms);
        self.started_ms = now_ms;
        self.phase_started_ms = now_ms;
        self.finished_ms = 0;
        // Une purge n'a pas de but au poids : sans cette remise à zéro, elle
        // hériterait de celui de l'infusion précédente et l'écran afficherait
        // un poids, balance éteinte.
        self.weight_goal = false;
        self.stop_reason = StopReason::None;
        self.state = State::Purge;
        true
    }

    pub fn purge_release(&mut self, now_ms: u64) -> bool {
        if self.state != State::Purge {
            return false;
        }
        self.finish(StopReason::PurgeReleased, now_ms);
        true
    }

    /// Ferme l'écran de résumé.
    pub fn dismiss(&mut self) -> bool {
        if self.state != State::Finished {
            return false;
        }
        self.state = State::Idle;
        self.stop_reason = StopReason::None;
        true
    }

    fn finish(&mut self, reason: StopReason, now_ms: u64) {
        self.finished_ms = now_ms;
        self.state = State::Finished;
        self.stop_reason = reason;
    }

    fn target_pump_pct(&self) -> u8 {
        self.config.brew_pump_pct.max(MINIMUM_BREW_PUMP_PCT)
    }

    fn enter_brew(&mut self, now_ms: u64, ramp_from_preinfusion: bool) {
        self.state = State::Brew;
        self.phase_started_ms = now_ms;
        let target_pct = self.target_pump_pct();
        // La pré-infusion peut tourner sous le plancher d'infusion : la rampe
        // ne part jamais en dessous de MINIMUM_BREW_PUMP_PCT, où la pompe à
        // engrenage tourne encore franchement.
        self.brew_ramp_start_pct = if ramp_from_preinfusion {
            self.config
                .preinfusion_pump_pct
                .clamp(MINIMUM_BREW_PUMP_PCT, target_pct)
        } else {
            target_pct
        };
        self.brew_pump_pct = self.brew_ramp_start_pct;
        self.brew_ramp_active = self.brew_pump_pct < target_pct;
        if self.brew_ramp_active {
            let difference_pct = target_pct - self.brew_ramp_start_pct;
            let step_count = difference_pct.div_ceil(BREW_RAMP_STEP_PCT);
            self.brew_ramp_step_period_ms = (BREW_RAMP_DURATION_MS / u64::from(step_count)) as u16;
        } else {
            self.brew_ramp_step_period_ms = 0;
        }
        self.brew_pressure_control_active = false;
        self.brew_pressure_integral_pct = f32::from(self.brew_pump_pct);
        self.last_brew_pressure_control_ms = now_ms;
        self.brew_pressure_history_len = 0;
        self.brew_pressure_derivative_active = true;
        self.last_brew_pressure_sample_ms = 0;
        self.pressure_setpoint_bar = self.config.target_pressure_bar;
        self.pressure_setpoint_rate_bar_s = 0.0;
        self.first_drop_ms = 0;
        self.flow_control_started = false;
        self.cup_flow_estimate_g_s = None;
        self.pressure_slope_bar_s = 0.0;
        self.last_flow_control_ms = now_ms;
        self.cup_flow_anchor_len = 0;
    }

    fn record_cup_flow_anchor(&mut self, now_ms: u64, input: &Input) {
        let due = self.cup_flow_anchor_len == 0
            || now_ms.wrapping_sub(self.cup_flow_anchors[self.cup_flow_anchor_len - 1].0)
                >= CUP_FLOW_ANCHOR_PERIOD_MS;
        if !due || !input.pressure_valid {
            return;
        }
        let anchor = (now_ms, input.weight_g, input.volume_ml, input.pressure_bar);
        if self.cup_flow_anchor_len == CUP_FLOW_ANCHORS {
            self.cup_flow_anchors.copy_within(1.., 0);
            self.cup_flow_anchors[CUP_FLOW_ANCHORS - 1] = anchor;
        } else {
            self.cup_flow_anchors[self.cup_flow_anchor_len] = anchor;
            self.cup_flow_anchor_len += 1;
        }
    }

    /// Débit en tasse, g/s : celui de la balance sur la fenêtre, plus l'écart
    /// entre le débit Digmesa courant et sa moyenne sur la même fenêtre, les
    /// deux corrigés de l'eau qui comprime le circuit. `None` tant que la
    /// fenêtre est trop courte.
    fn estimate_cup_flow_g_s(&self, now_ms: u64, input: &Input) -> Option<f32> {
        if self.cup_flow_anchor_len == 0 {
            return None;
        }
        let (t0, w0, v0, p0) = self.cup_flow_anchors[0];
        let span_ms = now_ms.wrapping_sub(t0);
        if span_ms < CUP_FLOW_MIN_WINDOW_MS {
            return None;
        }
        let span_s = span_ms as f32 / 1000.0;
        let compliance = CIRCUIT_COMPLIANCE_ML_PER_BAR;
        let scale_g_s = (input.weight_g - w0) / span_s;
        let digmesa_mean_ml_s =
            (input.volume_ml - v0 - compliance * (input.pressure_bar - p0)) / span_s;
        let digmesa_now_ml_s = input.flow_ml_s - compliance * self.pressure_slope_bar_s;
        Some((scale_g_s + digmesa_now_ml_s - digmesa_mean_ml_s).max(0.0))
    }

    /// Déplace la consigne de pression vers résistance × débit visé, la
    /// résistance étant lue comme pression / débit en tasse estimé.
    fn update_flow_control(&mut self, now_ms: u64, input: &Input) {
        let dt_s = now_ms.wrapping_sub(self.last_flow_control_ms) as f32 / 1000.0;
        self.last_flow_control_ms = now_ms;
        let Some(cup_g_s) = self.cup_flow_estimate_g_s else {
            return;
        };
        let floor_bar = self.flow_floor_bar();
        // Une galette qui ne coule presque plus remonte vers le plafond.
        let wanted_bar = if cup_g_s < FLOW_MIN_MEASURED_G_S {
            self.config.target_pressure_bar
        } else {
            (input.pressure_bar / cup_g_s * self.config.target_flow_g_s)
                .clamp(floor_bar, self.config.target_pressure_bar)
        };
        // Filtre du second ordre : la consigne suit la pression voulue avec
        // la constante de temps τ, plus la pente apprise, qui annule le
        // retard sur une rampe.
        let error_bar = wanted_bar - self.pressure_setpoint_bar;
        self.pressure_setpoint_rate_bar_s = (self.pressure_setpoint_rate_bar_s
            + error_bar * dt_s
                / (FLOW_CONTROL_TIME_CONSTANT_S * FLOW_SETPOINT_RATE_TIME_CONSTANT_S))
            .clamp(-FLOW_SETPOINT_MAX_RATE_BAR_S, FLOW_SETPOINT_MAX_RATE_BAR_S);
        let gain = (dt_s / FLOW_CONTROL_TIME_CONSTANT_S).min(1.0);
        self.pressure_setpoint_bar = (self.pressure_setpoint_bar
            + error_bar * gain
            + self.pressure_setpoint_rate_bar_s * dt_s)
            .clamp(floor_bar, self.config.target_pressure_bar);
        // Consigne en butée : la pente qui l'y pousse ne s'accumule pas.
        let at_floor =
            self.pressure_setpoint_bar <= floor_bar && self.pressure_setpoint_rate_bar_s < 0.0;
        let at_ceiling = self.pressure_setpoint_bar >= self.config.target_pressure_bar
            && self.pressure_setpoint_rate_bar_s > 0.0;
        if at_floor || at_ceiling {
            self.pressure_setpoint_rate_bar_s = 0.0;
        }
    }

    /// Range une nouvelle mesure et renvoie la pente en bar/s entre la plus
    /// ancienne des mesures gardées et celle-ci, ou `None` sans historique
    /// utile.
    fn record_brew_pressure(&mut self, sample_ms: u64, pressure_bar: f32) -> Option<f32> {
        let slope = if self.brew_pressure_history_len == 2 {
            let (oldest_ms, oldest_bar) = self.brew_pressure_history[0];
            let span_ms = sample_ms.wrapping_sub(oldest_ms);
            (span_ms > 0 && span_ms <= BREW_PRESSURE_SLOPE_MAX_SPAN_MS)
                .then(|| (pressure_bar - oldest_bar) / (span_ms as f32 / 1000.0))
        } else {
            None
        };
        if self.brew_pressure_history_len == 2 {
            self.brew_pressure_history[0] = self.brew_pressure_history[1];
            self.brew_pressure_history[1] = (sample_ms, pressure_bar);
        } else {
            self.brew_pressure_history[usize::from(self.brew_pressure_history_len)] =
                (sample_ms, pressure_bar);
            self.brew_pressure_history_len += 1;
        }
        slope
    }

    /// Avance le cycle ; renvoie la commande de pompe à émettre.
    pub fn tick(&mut self, now_ms: u64, input: &Input) -> Output {
        if self.state == State::Purge {
            if now_ms.wrapping_sub(self.started_ms) >= self.purge_duration_ms {
                self.finish(StopReason::PurgeTimeout, now_ms);
            } else {
                return Output {
                    pump_pct: self.config.purge_pump_pct,
                    ttl_ms: LEASE_MS,
                };
            }
        }
        if !self.active() {
            return Output::default();
        }

        if self.state == State::ThermalPreheat {
            let duration_ms = (self.config.brew_preheat_time_s * 1000.0) as u64;
            if now_ms.wrapping_sub(self.phase_started_ms) < duration_ms {
                return Output {
                    pump_pct: 0,
                    ttl_ms: LEASE_MS,
                };
            }
            self.state = State::Filling;
            self.started_ms = now_ms;
            self.phase_started_ms = now_ms;
            self.starting_weight_g = input.weight_g;
        }

        if self.weight_goal {
            let delta = input.weight_g - self.starting_weight_g;
            if !input.scale_present || delta < -SCALE_BACKWARDS_G {
                self.finish(StopReason::ScaleLost, now_ms);
                return Output::default();
            }
            if delta >= self.stop_weight_g() {
                self.finish(StopReason::TargetWeight, now_ms);
                return Output::default();
            }
        } else if now_ms.wrapping_sub(self.started_ms)
            >= u64::from(self.config.target_time_s) * 1000
        {
            self.finish(StopReason::TargetTime, now_ms);
            return Output::default();
        }

        if self.state == State::Filling {
            let elapsed = now_ms.wrapping_sub(self.started_ms);
            if elapsed < FILLING_PRESSURE_GUARD_MS {
                return Output {
                    pump_pct: self.config.filling_pump_pct,
                    ttl_ms: LEASE_MS,
                };
            }

            // Pression absolue : headspace plein et galette mouillée. Le
            // volume à 1 bar ne suit pas la mouture (23,5 à 30,7 ml du 26/09
            // au 04/10). La pression au repos, jusqu'à 1,44 bar, retombe
            // pendant la garde.
            let mut pressure_done = false;
            if input.pressure_valid && input.pressure_bar >= self.config.filling_pressure_bar {
                if self.filling_pressure_since_ms == 0 {
                    self.filling_pressure_since_ms = now_ms;
                }
                pressure_done = now_ms.wrapping_sub(self.filling_pressure_since_ms)
                    >= FILLING_PRESSURE_CONFIRM_MS;
            } else {
                self.filling_pressure_since_ms = 0;
            }

            let time_done = elapsed >= u64::from(self.config.filling_time_s) * 1000;
            if !time_done && !pressure_done {
                return Output {
                    pump_pct: self.config.filling_pump_pct,
                    ttl_ms: LEASE_MS,
                };
            }

            if self.effective_preinfusion_mode == PreinfusionMode::NONE
                || (self.effective_preinfusion_mode == PreinfusionMode::TIME
                    && self.config.preinfusion_time_s == 0)
            {
                self.enter_brew(now_ms, false);
            } else {
                self.state = State::Preinfusion;
                self.phase_started_ms = now_ms;
                // Référence de la goutte prise ici, pas au départ de la
                // pompe : la vibration du remplissage à pleine puissance peut
                // décaler la cellule de plusieurs dixièmes de gramme (+0,6 g
                // le 26/11), assez pour finir la pré-infusion aussitôt. Une
                // goutte tombée pendant le remplissage continue de peser et
                // la termine dans la foulée.
                self.preinfusion_start_weight_g = input.drop_weight();
            }
        }

        if self.state == State::Preinfusion {
            let mut done = false;
            if self.effective_preinfusion_mode.has(PreinfusionMode::TIME) {
                done |= now_ms.wrapping_sub(self.phase_started_ms)
                    >= u64::from(self.config.preinfusion_time_s) * 1000;
            }
            if self.preinfusion_scale_armed
                && input.drop_weight() - self.preinfusion_start_weight_g >= 0.1
            {
                done = true;
            }
            if !done {
                return Output {
                    pump_pct: self.config.preinfusion_pump_pct,
                    ttl_ms: LEASE_MS,
                };
            }
            self.enter_brew(now_ms, true);
        }
        // La pente se suit dès la rampe, pour être prête quand le PI prend la
        // main.
        let new_pressure_sample = self.state == State::Brew
            && input.pressure_valid
            && input.pressure_sample_ms != self.last_brew_pressure_sample_ms;
        let mut pressure_slope_bar_s = None;
        if new_pressure_sample {
            self.last_brew_pressure_sample_ms = input.pressure_sample_ms;
            pressure_slope_bar_s =
                self.record_brew_pressure(input.pressure_sample_ms, input.pressure_bar);
            if let Some(slope) = pressure_slope_bar_s {
                self.pressure_slope_bar_s = slope;
            }
        }
        if self.state == State::Brew && self.flow_control_enabled() {
            self.record_cup_flow_anchor(now_ms, input);
            self.cup_flow_estimate_g_s = if input.flow_valid && input.pressure_valid {
                self.estimate_cup_flow_g_s(now_ms, input)
            } else {
                None
            };
            if self.first_drop_ms == 0 && input.weight_g - self.starting_weight_g >= FIRST_DROP_G {
                self.first_drop_ms = now_ms;
            }
            if !self.flow_control_started
                && self.first_drop_ms != 0
                && input.pressure_valid
                && input.pressure_bar
                    >= self.config.target_pressure_bar * FLOW_CONTROL_ACTIVATION_FRACTION
            {
                self.flow_control_started = true;
                self.last_flow_control_ms = now_ms;
            }
            if self.flow_control_started {
                self.update_flow_control(now_ms, input);
            }
        }
        if self.state == State::Brew && self.brew_ramp_active {
            let target_pct = self.target_pump_pct();
            let completed_steps = now_ms.wrapping_sub(self.phase_started_ms)
                / u64::from(self.brew_ramp_step_period_ms);
            let requested_pct = u64::from(self.brew_ramp_start_pct)
                + completed_steps * u64::from(BREW_RAMP_STEP_PCT);
            self.brew_pump_pct = requested_pct.min(u64::from(target_pct)) as u8;
            let pressure_error_bar = self.pressure_setpoint_bar - input.pressure_bar;
            let minimum_bumpless_command_pct = f32::from(MINIMUM_BREW_PUMP_PCT)
                + BREW_PRESSURE_KP_PCT_PER_BAR * pressure_error_bar;
            let pressure_control_ready = input.pressure_valid
                && input.pressure_bar
                    >= self.pressure_setpoint_bar * BREW_PRESSURE_ACTIVATION_FRACTION
                && f32::from(self.brew_pump_pct) >= minimum_bumpless_command_pct;
            if pressure_control_ready {
                // Une galette restrictive peut approcher la cible avant la fin
                // de la rampe. Laisser alors le PI prendre la main depuis la
                // commande courante évite de poursuivre mécaniquement jusqu'au
                // plafond.
                self.brew_ramp_active = false;
            } else if self.brew_pump_pct >= target_pct {
                self.brew_ramp_active = false;
                self.brew_pressure_integral_pct = f32::from(self.brew_pump_pct);
                self.last_brew_pressure_control_ms = now_ms;
            }
        }
        if self.state == State::Brew && !self.brew_ramp_active && new_pressure_sample {
            // Une commande par nouvelle mesure, toutes les ≈ 100 ms. Cette date
            // n'avance que lorsqu'une commande PI est réellement calculée :
            // une courte absence de mesure ne réduit donc pas Ki.
            let control_elapsed_ms = now_ms
                .wrapping_sub(self.last_brew_pressure_control_ms)
                .min(BREW_PRESSURE_MAX_INTEGRATION_PERIOD_MS);
            self.last_brew_pressure_control_ms = now_ms;
            let error_bar = self.pressure_setpoint_bar - input.pressure_bar;
            let pump_floor = f32::from(MINIMUM_BREW_PUMP_PCT);
            let pump_ceiling = f32::from(self.target_pump_pct());
            if self.brew_pressure_control_active
                && pressure_slope_bar_s.is_some_and(|slope| slope <= 0.0)
            {
                self.brew_pressure_derivative_active = false;
            }
            let derivative_pct = if self.brew_pressure_derivative_active {
                BREW_PRESSURE_KD_PCT_PER_BAR_PER_SECOND * pressure_slope_bar_s.unwrap_or(0.0)
            } else {
                0.0
            };

            if !self.brew_pressure_control_active
                && input.pressure_bar
                    >= self.pressure_setpoint_bar * BREW_PRESSURE_ACTIVATION_FRACTION
            {
                // Initialiser I pour que P + I reproduise la commande
                // courante. Le terme dérivé, lui, s'applique dès cette
                // commande : sur une montée rapide, il coupe la pompe avant
                // la cible.
                self.brew_pressure_control_active = true;
                self.brew_pressure_integral_pct = (f32::from(self.brew_pump_pct)
                    - BREW_PRESSURE_KP_PCT_PER_BAR * error_bar)
                    .clamp(pump_floor, pump_ceiling);
            } else if self.brew_pressure_control_active {
                let proportional_pct = BREW_PRESSURE_KP_PCT_PER_BAR * error_bar;
                let candidate_integral_pct = self.brew_pressure_integral_pct
                    + BREW_PRESSURE_KI_PCT_PER_BAR_SECOND
                        * error_bar
                        * (control_elapsed_ms as f32 / 1000.0);
                let candidate_output_pct =
                    proportional_pct + candidate_integral_pct - derivative_pct;

                // Anti-windup conditionnel : ne pas pousser davantage
                // l'intégrale lorsqu'une saturation empêche déjà la commande
                // demandée.
                let winds_up_high = candidate_output_pct > pump_ceiling && error_bar > 0.0;
                let winds_up_low = candidate_output_pct < pump_floor && error_bar < 0.0;
                if !winds_up_high && !winds_up_low {
                    self.brew_pressure_integral_pct =
                        candidate_integral_pct.clamp(pump_floor, pump_ceiling);
                }
            }

            if self.brew_pressure_control_active {
                let output_pct = (BREW_PRESSURE_KP_PCT_PER_BAR * error_bar
                    + self.brew_pressure_integral_pct
                    - derivative_pct)
                    .clamp(pump_floor, pump_ceiling);
                self.brew_pump_pct = libm::roundf(output_pct) as u8;
            }
        }
        Output {
            pump_pct: self.brew_pump_pct,
            ttl_ms: LEASE_MS,
        }
    }
}
