//! Cycle café : précharge thermique, phases du profil (déléguées au moteur de
//! phases du crate `brew`), fin d'infusion et purge. Aucune dépendance au bus
//! ni à l'horloge : le temps est un argument.

use alloc::sync::Arc;

use brew::{Engine, EngineParams, EngineStop, Inputs, Kind, Outputs};

pub use brew::Regulation;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum State {
    #[default]
    Idle,
    ThermalPreheat,
    /// Les phases du profil, jouées par le moteur.
    Phases,
    Finished,
    Purge,
}

/// Raison d'arrêt, journalisée telle quelle (`BREW_STOPPED`) : les numéros ne
/// changent pas. Le 1 est réservé (ancien arrêt au temps).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum StopReason {
    #[default]
    None = 0,
    TargetWeight = 2,
    Manual = 3,
    ScaleLost = 4,
    PurgeReleased = 5,
    PurgeTimeout = 6,
    /// La dernière phase du profil est finie.
    PhasesDone = 7,
}

/// Réglages utiles au cycle (sous-ensemble de [`crate::config::Config`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub profile: Arc<brew::Profile>,
    /// Plancher et plafond de la pompe en infusion.
    pub engine: EngineParams,
    pub brew_preheat_time_s: f32,
    pub purge_pump_pct: u8,
    pub purge_max_s: u16,
}

impl From<&crate::config::Config> for Config {
    fn from(c: &crate::config::Config) -> Self {
        Self {
            profile: c.profile.clone(),
            engine: EngineParams {
                pump_min_pct: f32::from(crate::config::MINIMUM_BREW_PUMP_PCT),
                pump_max_pct: f32::from(c.brew_pump_max_pct),
            },
            brew_preheat_time_s: c.brew_preheat_time_s,
            purge_pump_pct: c.purge_pump_pct,
            purge_max_s: c.purge_max_s,
        }
    }
}

/// Mesures lues à chaque pas.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Input {
    pub weight_g: f32,
    pub scale_present: bool,
    pub pressure_bar: f32,
    pub pressure_valid: bool,
    /// Date de réception de `pressure_bar`, sur l'horloge de `tick` : le
    /// moteur calcule une commande à chaque nouvelle mesure, et la pente se
    /// lit entre ces dates.
    pub pressure_sample_ms: u64,
    /// Débit du Digmesa sur les dernières impulsions, déjà borné par le
    /// temps écoulé depuis la dernière : une impulsion qui tarde fait baisser
    /// la lecture sans l'attendre.
    pub flow_ml_s: f32,
    pub flow_valid: bool,
    /// Volume cumulé du Digmesa.
    pub volume_ml: f32,
}

/// Commande de pompe et durée de validité (bail) à envoyer en SET.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Output {
    pub pump_pct: u8,
    pub ttl_ms: u16,
}

const LEASE_MS: u16 = 500;
const SCALE_BACKWARDS_G: f32 = 5.0;

/// Machine d'état du cycle.
#[derive(Debug, Clone)]
pub struct Machine {
    state: State,
    stop_reason: StopReason,
    config: Config,
    /// Début du temps d'infusion (fin de la pré-chauffe) ; 0 tant qu'il n'a
    /// pas commencé.
    started_ms: u64,
    phase_started_ms: u64,
    finished_ms: u64,
    /// Durée de la purge en cours, au bout de laquelle la pompe s'arrête.
    purge_duration_ms: u64,
    starting_weight_g: f32,
    weight_goal: bool,
    /// Présent de la fin de la pré-chauffe jusqu'à la fermeture du résumé.
    engine: Option<Engine>,
    /// Sortie du dernier pas du moteur.
    last: Outputs,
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
            engine: None,
            last: Outputs::default(),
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
            State::ThermalPreheat | State::Phases | State::Purge
        )
    }

    /// Une infusion (pas une purge) est en cours ou vient de finir.
    pub fn weight_goal(&self) -> bool {
        self.weight_goal
    }

    pub fn starting_weight_g(&self) -> f32 {
        self.starting_weight_g
    }

    /// Poids cible du profil du cycle, g ; `None` hors infusion.
    pub fn target_weight_g(&self) -> Option<f32> {
        self.engine.as_ref().and_then(Engine::target_weight_g)
    }

    /// Poids en tasse, compté depuis la tare, qui arrête la pompe : poids
    /// cible moins anticipation ; 0 hors infusion.
    pub fn stop_weight_g(&self) -> f32 {
        self.engine
            .as_ref()
            .and_then(Engine::stop_weight_g)
            .unwrap_or(0.0)
    }

    /// Nature de la phase en cours ; `None` avant les phases et hors cycle.
    pub fn kind(&self) -> Option<Kind> {
        match self.state {
            State::Phases | State::Finished => self.engine.as_ref().map(Engine::kind),
            _ => None,
        }
    }

    /// Indice de la phase en cours (la dernière, une fois fini).
    pub fn phase_index(&self) -> Option<usize> {
        self.kind()?;
        self.engine.as_ref().map(Engine::phase)
    }

    /// Nom de la phase en cours, vide hors des phases.
    pub fn phase_name(&self) -> &str {
        self.phase_index()
            .and_then(|i| self.engine.as_ref()?.profile().phases.get(i))
            .map_or("", |phase| phase.name.as_str())
    }

    /// Consigne du PI de pression pendant l'infusion, 0 en dehors.
    pub fn pressure_setpoint_bar(&self) -> f32 {
        if self.state == State::Phases {
            self.last.pressure_setpoint_bar.unwrap_or(0.0)
        } else {
            0.0
        }
    }

    /// Consigne ou limite de débit de la phase, ml/s ; `None` sans.
    pub fn flow_setpoint_ml_s(&self) -> Option<f32> {
        (self.state == State::Phases)
            .then_some(self.last.flow_setpoint_ml_s)
            .flatten()
    }

    /// Régulation qui tient la pompe en ce moment.
    pub fn regulation(&self) -> Regulation {
        if self.state == State::Phases {
            self.last.regulation
        } else {
            Regulation::Off
        }
    }

    /// Débit en tasse estimé, g/s ; `None` hors phases `ramp` et `brew`, ou
    /// tant que l'estimation n'est pas calculable.
    pub fn cup_flow_g_s(&self) -> Option<f32> {
        if self.state == State::Phases {
            self.engine.as_ref().and_then(Engine::cup_flow_g_s)
        } else {
            None
        }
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
        if self.state == State::Phases
            && let Some(engine) = &self.engine
        {
            return engine.phase_elapsed_ms(now_ms);
        }
        if self.phase_started_ms == 0 || now_ms < self.phase_started_ms {
            0
        } else {
            (now_ms - self.phase_started_ms) as u32
        }
    }

    /// Démarre une infusion ; `false` si un cycle est déjà actif ou si la
    /// balance est absente.
    pub fn start(&mut self, now_ms: u64, config: &Config, input: &Input) -> bool {
        if self.active() || !input.scale_present {
            return false;
        }
        self.config = config.clone();
        self.phase_started_ms = now_ms;
        self.finished_ms = 0;
        self.weight_goal = true;
        self.stop_reason = StopReason::None;
        self.last = Outputs::default();
        if self.config.brew_preheat_time_s > 0.0 {
            self.started_ms = 0;
            self.engine = None;
            self.state = State::ThermalPreheat;
        } else {
            self.begin_phases(now_ms, input);
        }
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
        self.config = config.clone();
        self.purge_duration_ms = u64::from(duration_ms);
        self.started_ms = now_ms;
        self.phase_started_ms = now_ms;
        self.finished_ms = 0;
        // Une purge n'a pas de but au poids : sans cette remise à zéro, elle
        // hériterait de celui de l'infusion précédente et l'écran afficherait
        // un poids, balance éteinte.
        self.weight_goal = false;
        self.engine = None;
        self.last = Outputs::default();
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
        self.engine = None;
        self.last = Outputs::default();
        true
    }

    fn finish(&mut self, reason: StopReason, now_ms: u64) {
        self.finished_ms = now_ms;
        self.state = State::Finished;
        self.stop_reason = reason;
    }

    /// Début du temps d'infusion et de la tare : le moteur prend le poids et
    /// le volume à son premier pas.
    fn begin_phases(&mut self, now_ms: u64, input: &Input) {
        self.state = State::Phases;
        self.started_ms = now_ms;
        self.phase_started_ms = now_ms;
        self.starting_weight_g = input.weight_g;
        self.engine = Some(Engine::new(
            &self.config.profile,
            self.config.engine,
            now_ms,
        ));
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
            self.begin_phases(now_ms, input);
        }

        let delta = input.weight_g - self.starting_weight_g;
        if !input.scale_present || delta < -SCALE_BACKWARDS_G {
            self.finish(StopReason::ScaleLost, now_ms);
            return Output::default();
        }

        let Some(engine) = self.engine.as_mut() else {
            self.finish(StopReason::PhasesDone, now_ms);
            return Output::default();
        };
        let inputs = Inputs {
            pressure_bar: input.pressure_valid.then_some(input.pressure_bar),
            pressure_sample_ms: input.pressure_sample_ms,
            pump_flow_ml_s: input.flow_ml_s,
            pumped_ml: input.volume_ml,
            weight_g: Some(input.weight_g),
        };
        self.last = engine.tick(now_ms, &inputs);
        if let Some(stop) = self.last.done {
            self.finish(
                match stop {
                    EngineStop::PhasesDone => StopReason::PhasesDone,
                    EngineStop::TargetWeight => StopReason::TargetWeight,
                },
                now_ms,
            );
            return Output::default();
        }
        Output {
            pump_pct: libm::roundf(self.last.pump_pct).clamp(0.0, 100.0) as u8,
            ttl_ms: LEASE_MS,
        }
    }
}
