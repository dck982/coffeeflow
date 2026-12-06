//! Le cœur de l'écran : une machine à états sans matériel.
//!
//! # Frontière
//!
//! [`Core`] possède tout l'état logique (instantané, cycle d'infusion,
//! régulation de chauffe, capture HF, présence CAN, configuration). Il n'a ni
//! tâche, ni verrou, ni horloge propre :
//!
//! - **Entrées** : des appels de méthode (ou [`Core::handle`] avec une
//!   [`Input`]) qui portent un [`Clock`] (horloge monotone en µs, heure
//!   murale facultative). Trame CAN reçue, pesée ou échantillon SCACE BLE,
//!   codes ADS1115, appui tactile, action de l'UI ou de HTTP, pas du
//!   minuteur ([`Core::tick`], toutes les 50 ms), état du réseau.
//! - **Sorties** : [`Core::drain_outputs`] rend les [`Output`] produites
//!   depuis le dernier appel : trames CAN à émettre (l'appelant les envoie sur
//!   le TWAI, les recopie sur le pont série et les publie sur le WebSocket,
//!   comme `can_link::send_message` du C++), commandes BLE, demandes de
//!   radio, oubli du réseau, trames FLASH_CTRL des capteurs. L'état se lit par
//!   [`Core::snapshot`].
//! - **Configuration** : synchrone, via le [`ConfigStore`] possédé par le
//!   cœur (écriture NVS), pour que `/config` puisse répondre `500 storage`
//!   sans avoir rien changé.
//!
//! Un seul propriétaire sérialise les entrées et vide les sorties après chaque
//! appel. Les services matériels transmettent leurs événements au propriétaire
//! plutôt que de tenir un verrou pendant une écriture flash.
//!
//! ```
//! use screen_core::config::MemoryConfigStore;
//! use screen_core::core::{Clock, Core, Input, Output};
//!
//! let mut core = Core::new(MemoryConfigStore::default(), Clock::new(1_000_000));
//! // La plateforme fournit l'état réellement lu en NVS.
//! core.handle(Clock::new(1_000_000), Input::CredentialsPresent(false));
//! core.handle(Clock::new(1_050_000), Input::Tick);
//! let snapshot = core.snapshot(Clock::new(1_050_000));
//! assert!(snapshot.provisioning);
//! assert!(!snapshot.ble_enabled);
//! assert!(core.drain_outputs().iter().any(|out| matches!(out, Output::Radio(_))));
//! ```

use alloc::vec::Vec;

use protocol::messages::{
    ConfirmSensorsOtaPayload, FlashCtrlPayload, LogPayload, MaintenanceValvePayload,
    NodeIdentityPayload, ReqStatusPayload, SetHeatingPayload, SetHeatingPowerPayload, SetPayload,
};
use protocol::{
    Dest, FIRMWARE_VERSION, Frame, LogCode, LogSeverity, Message, MessageType, Node,
    heating_protocol_supported,
};

use crate::calibration;
use crate::can_link::{self, Inbound, OtaConfirmState, Presence};
use crate::config::{
    self, BREW_TEMPERATURE_TOLERANCE_C, Config, ConfigManager, ConfigResult, ConfigStatus,
    ConfigStore, LoadReport,
};
use crate::enclosure;
use crate::events::{EventKind, EventLog};
use crate::guided::{Guided, Press, RINSE_US, Request, Session};
use crate::hf_capture::{self, Capture, Origin, SampleMode};
use crate::machine::{self, Machine};
use crate::ntc;
use crate::sample_schedule::SampleSchedule;
use crate::scace;
use crate::scale_cell::{
    Calibration, CalibrationNote, CalibrationStep, CellScale, Job, ScaleSource,
};
use crate::shot_summary::{ShotSample, ShotSampleMode, ShotSummaryBuilder};
use crate::snapshot::{CycleState, FlashTarget, Freshness, NetworkState, PhaseName, Snapshot};
use crate::thermal::{self, Controller, Flow};

// --- Constantes -----------------------------------------------------------------

/// Lissage du débitmètre Digmesa : nombre d'impulsions de la fenêtre.
const FLOW_WINDOW_PULSES: u32 = 10;
/// Fenêtre du débit donné à la régulation au débit : 3 impulsions, ≈ 1,2 ml,
/// une nouvelle valeur toutes les ≈ 0,3 s à 1,4 ml/s. Les impulsions sont
/// datées à la milliseconde par la sensors : la fenêtre courte n'arrondit pas
/// le débit, elle le rend seulement plus sensible aux irrégularités de la
/// turbine.
const CONTROL_FLOW_PULSES: u32 = 3;
/// Au début d'un écoulement, le débit se lit dès 3 impulsions (≈ 0,25 s à
/// 3,5 ml/s), sur une fenêtre plus courte.
const FLOW_MIN_PULSES: u32 = 3;
/// Une impulsion après plus d'une seconde de silence ouvre un nouvel
/// écoulement. L'historique précédent ne sert plus d'ancre : son horodatage
/// sur 16 bits reboucle toutes les 65,5 s, et le débit qu'il donnait tombait
/// au hasard entre 0,04 et 60 ml/s.
const FLOW_RUN_GAP_MS: i64 = 1000;
const FLOW_SILENCE_MS: i64 = 3000;
/// Pas de la tâche de télémétrie.
pub const TELEMETRY_TICK_MS: u32 = 50;
const SCALE_PRESENT_MS: i64 = 2000;
/// Période demandée pour STATUS_SCALE : chaque conversion du NAU7802 (40 SPS).
const SCALE_STATUS_PERIOD_MS: u16 = 25;
const HF_CAPTURE_SCHEDULE: SampleSchedule = SampleSchedule::new(
    hf_capture::PERIOD_MS as i64 * 1000,
    TELEMETRY_TICK_MS as i64 * 1000 / 2,
);
/// Période de la paire NTC/A2 de l'ADS1115.
const BOILER_PAIR_PERIOD_MS: i64 = 100;
const FLOW_HISTORY_CAPACITY: usize = 16;
/// Largeur d'une commande de chauffe, en ms.
const HEATING_POWER_LEASE_MS: u16 = 1500;
const HEATING_STATUS_PERIOD_MS: u16 = 250;
const ENCLOSURE_STATUS_PERIOD_MS: u16 = 1000;
/// La sonde de pression est sur J10 des capteurs : son ADS1115 convertit à
/// 16 SPS, et 100 ms est leur plancher.
const PRESSURE_STATUS_PERIOD_MS: u16 = 100;
/// Vie maximale d'une demande `set_heating`.
pub const SET_HEATING_MAX_MS: u16 = 30000;
/// Consigne vapeur à l'entrée du mode, à la sonde NTC (sans l'offset de
/// l'infusion), comme la machine d'origine. Non persistée : chaque entrée
/// repart de cette valeur.
pub const STEAM_TARGET_DEFAULT_C: f32 = 130.0;
pub const STEAM_TARGET_MIN_C: f32 = 115.0;
pub const STEAM_TARGET_MAX_C: f32 = 135.0;
/// Le mode vapeur se quitte seul après cette durée sans entrée ni réglage.
pub const STEAM_TIMEOUT_MS: i64 = 10 * 60 * 1000;

// --- Types publics ----------------------------------------------------------------

/// Heure fournie à chaque appel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clock {
    /// Horloge monotone en microsecondes depuis le boot : tout ce qui mesure
    /// une durée s'appuie dessus.
    pub mono_us: i64,
    /// Heure murale en secondes Unix, `None` tant que l'heure n'est pas
    /// connue (SNTP non synchronisé).
    pub wall_unix_s: Option<i64>,
}

impl Clock {
    pub const fn new(mono_us: i64) -> Self {
        Self {
            mono_us,
            wall_unix_s: None,
        }
    }

    pub const fn with_wall(mono_us: i64, wall_unix_s: i64) -> Self {
        Self {
            mono_us,
            wall_unix_s: Some(wall_unix_s),
        }
    }
}

/// Origine d'une action : HTTP ne peut jamais lancer d'infusion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionSource {
    Ui,
    Http,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TelemetryProfile {
    Idle,
    Active,
    Suspended,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    /// Poids cible du profil, en grammes (10 à 100 par 0,5) : remplace chaque
    /// condition égale à l'ancien poids cible. Réservée à l'UI.
    SetTargetWeight(f32),
    /// Anticipation d'arrêt du profil, en grammes (0 à 20 par 0,5). Réservée
    /// à l'UI.
    SetStopLead(f32),
    SetActuators,
    SetBrewActuators,
    SetHeating,
    StartBrew,
    StopBrew,
    ResetSensors,
    PurgePress,
    PurgeRelease,
    Tare,
    /// Calibration de la cellule : zéro plateau vide. Réservée à l'UI.
    ScaleCalibrateZero,
    /// Calibration de la cellule : `SCALE_CALIBRATION_MASS_G` posés.
    ScaleCalibrateMass,
    DismissSummary,
    StartFlash,
    /// Vidange chaudière : vanne seule, pompe à 0, pour 30 s au plus. Exige le
    /// chauffage désactivé ; les capteurs coupent aussi la chauffe pendant
    /// l'ouverture.
    OpenMaintenanceValve,
    CloseMaintenanceValve,
    /// Ouvre l'infusion guidée. Réservée à l'UI, comme `StartBrew`.
    GuidedOpen,
    /// Bouton d'action du guide : rinçage ou infusion selon l'écran.
    GuidedNext,
    /// Abandonne le guide, rinçage en cours coupé.
    GuidedQuit,
    /// Entre en mode vapeur à [`STEAM_TARGET_DEFAULT_C`]. Réservée à l'UI.
    SteamEnter,
    /// Revient à la consigne d'infusion. Réservée à l'UI.
    SteamExit,
    /// Consigne vapeur à la sonde, de [`STEAM_TARGET_MIN_C`] à
    /// [`STEAM_TARGET_MAX_C`] par degré. Réservée à l'UI.
    SetSteamTarget(f32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionStatus {
    Ok,
    Unavailable,
    BusLost,
    Locked,
    PumpNotReady,
    CycleActive,
    NoCycle,
    InvalidValue,
    /// Pas de balance : une infusion ne démarre pas.
    NoScale,
}

impl ActionStatus {
    /// Texte du champ `reason` de la réponse `/action`.
    pub const fn reason(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Unavailable => "unavailable",
            Self::BusLost => "bus_lost",
            Self::Locked => "locked",
            Self::PumpNotReady => "pump_not_ready",
            Self::CycleActive => "cycle_active",
            Self::NoCycle => "no_cycle",
            Self::InvalidValue => "invalid_value",
            Self::NoScale => "no_scale",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BrewActuatorsCommand {
    pub pump_pct: u8,
    pub ttl_ms: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HeatingCommand {
    pub on: bool,
    pub duration_ms: u16,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActionCommand {
    pub action: Action,
    pub brew: BrewActuatorsCommand,
    pub heating: HeatingCommand,
    /// Durée d'une `PurgePress` ; 0 pour `purge.max_s`.
    pub purge_duration_ms: u32,
}

impl ActionCommand {
    pub const fn new(action: Action) -> Self {
        Self {
            action,
            brew: BrewActuatorsCommand {
                pump_pct: 0,
                ttl_ms: 0,
            },
            heating: HeatingCommand {
                on: false,
                duration_ms: 0,
            },
            purge_duration_ms: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionResult {
    pub status: ActionStatus,
    pub reason: &'static str,
}

impl ActionResult {
    pub const fn of(status: ActionStatus) -> Self {
        Self {
            status,
            reason: status.reason(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticStatus {
    Ok,
    BusLost,
    PumpNotReady,
    Locked,
}

/// Commande destinée à la tâche BLE.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BleCommand {
    /// Commande Acaia TARE (écrire [`crate::acaia::tare_frame`]).
    Tare,
    /// Pendant un cycle ou une capture, publier chaque pesée
    /// (`Session::set_active`) ; sinon une par seconde.
    SetActive(bool),
    /// `scace.enabled` est faux : couper la connexion à la sonde.
    DisconnectScace,
}

/// État Wi-Fi voulu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WifiRequest {
    /// Radio Wi-Fi arrêtée (bascule des réglages sur OFF).
    Off,
    /// Station, identifiants en NVS. Une panne ne relance jamais l'AP.
    Sta,
    /// Point d'accès de provisioning (aucun identifiant en NVS).
    Provisioning,
}

/// État radio voulu : Wi-Fi et BLE tournent ensemble, sauf en provisioning où
/// le BLE est coupé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RadioRequest {
    pub wifi: WifiRequest,
    pub ble: bool,
}

/// Sorties du cœur, à exécuter par l'appelant dans l'ordre.
#[derive(Debug, Clone, PartialEq)]
pub enum Output {
    /// Trame CAN à émettre sur le bus ; recopier aussi sur le pont série et
    /// le WebSocket.
    Can(Frame),
    Ble(BleCommand),
    /// L'état radio voulu a changé.
    Radio(RadioRequest),
    /// Effacer les identifiants Wi-Fi, puis appeler
    /// [`Core::set_credentials_present`]`(false)`.
    ForgetNetwork,
    /// Acquittement des capteurs pour la mise à jour OTA proxy (FLASH_CTRL).
    SensorsFlashCtrl(FlashCtrlPayload),
}

/// Entrées, pour une boucle d'événements. Chaque variante correspond à la
/// méthode du même nom de [`Core`].
#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    Tick,
    CanFrame(Frame),
    ScaleConnection(bool),
    ScaleWeight(f32),
    ScaceConnection(bool),
    ScaceSample(scace::Sample),
    BoilerNtc {
        a0_raw: i16,
        a1_raw: i16,
        read_ok: bool,
    },
    PressureA2 {
        raw: i16,
        read_ok: bool,
    },
    TouchReady(bool),
    TouchPress,
    Network {
        state: NetworkState,
        ipv4_address: u32,
    },
    BootTimeSyncing(bool),
    CredentialsPresent(bool),
    WifiEnabled(bool),
    HeapStats {
        free: u32,
        largest: u32,
        minimum: u32,
    },
    Action {
        command: ActionCommand,
        source: ActionSource,
    },
    PutConfig(Config),
    ResetConfig,
    ForgetNetwork,
    Event(EventKind),
}

/// Réponse synchrone d'une entrée.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reply {
    None,
    Action(ActionResult),
    Config(ConfigResult),
}

/// Début de mise à jour : voir [`Core::begin_flash`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlashStart {
    Refused,
    Started,
    /// Cible capteurs : un STOP est parti. Appeler [`Core::poll_flash_stop`]
    /// toutes les 25 ms, 20 fois au plus, puis
    /// [`Core::cancel_pending_flash`].
    AwaitingStop,
}

#[derive(Debug, Clone, Copy, Default)]
struct LastShot {
    available: bool,
    weight_g: f32,
    duration_ms: u32,
    flow_ml_s: f32,
    unix_s: i64,
}

#[derive(Debug, Clone, Copy)]
struct FlowSample {
    pulses: u32,
    edge_ms: u16,
}

#[derive(Debug, Clone, Copy)]
struct PendingFlash {
    target: FlashTarget,
    total: u32,
    old_actuators_received_us: i64,
    old_heating_received_us: i64,
}

#[derive(Debug, Clone, Copy, Default)]
struct Timestamps {
    pressure_received_us: i64,
    boiler_received_us: i64,
    /// Dernière lecture valide du SHT40 du boîtier.
    enclosure_received_us: i64,
    /// Dernière lecture valide du TMP102 du boîtier des capteurs.
    sensors_enclosure_received_us: i64,
    pressure_last_valid_us: i64,
    flow_received_us: i64,
    pump_received_us: i64,
    actuators_received_us: i64,
    heating_received_us: i64,
    heating_deadline_us: i64,
    last_sensors_message_us: i64,
    /// Réception du dernier PING/PONG des capteurs, base de leur uptime.
    sensors_identity_received_us: i64,
    last_flow_edge_received_us: i64,
    /// Dernière pesée Acaia.
    scale_received_us: i64,
    /// Dernière trame STATUS_SCALE avec FLAG_VALID.
    cell_received_us: i64,
    /// Dernière trame SCACE avec température, 0 sinon.
    scace_received_us: i64,
}

struct Periods {
    flow: u16,
    pump: u16,
    actuators: u16,
}

const fn periods_for(profile: TelemetryProfile) -> Periods {
    match profile {
        TelemetryProfile::Idle => Periods {
            flow: 1000,
            pump: 1000,
            actuators: 1000,
        },
        TelemetryProfile::Active => Periods {
            flow: 100,
            pump: 100,
            actuators: 200,
        },
        TelemetryProfile::Suspended => Periods {
            flow: 0,
            pump: 0,
            actuators: 0,
        },
    }
}

fn age_ms(received_us: i64, now: i64) -> u32 {
    if received_us == 0 {
        u32::MAX
    } else {
        ((now - received_us) / 1000) as u32
    }
}

fn freshness(received_us: i64, period_ms: u16, now: i64) -> Freshness {
    if received_us == 0 || now - received_us > 3 * 1000 * 1000 {
        return Freshness::Missing;
    }
    if now - received_us > i64::from(2 * u32::from(period_ms)) * 1000 {
        Freshness::Stale
    } else {
        Freshness::Fresh
    }
}

fn cycle_state(machine: &Machine) -> CycleState {
    match machine.state() {
        machine::State::Idle => CycleState::Idle,
        machine::State::ThermalPreheat => CycleState::ThermalPreheat,
        machine::State::Phases => match machine.kind() {
            Some(brew::Kind::Filling) => CycleState::Filling,
            Some(brew::Kind::Preinfusion) => CycleState::Preinfusion,
            _ => CycleState::Brew,
        },
        machine::State::Finished => CycleState::Finished,
        machine::State::Purge => CycleState::Purge,
    }
}

/// Indice de la phase du profil en cours de jeu ; `None` avant (pré-chauffe),
/// après (résumé) et hors infusion.
fn playing_phase(machine: &Machine) -> Option<u8> {
    if machine.state() == machine::State::Phases {
        machine.phase_index().map(|i| i as u8)
    } else {
        None
    }
}

fn sample_mode(machine: &Machine) -> SampleMode {
    match machine.state() {
        machine::State::ThermalPreheat => SampleMode::ThermalPreheat,
        machine::State::Phases => match machine.kind() {
            Some(brew::Kind::Filling) => SampleMode::Filling,
            Some(brew::Kind::Preinfusion) => SampleMode::Preinfusion,
            Some(brew::Kind::Ramp) => SampleMode::Ramp,
            _ => SampleMode::Infusion,
        },
        _ => SampleMode::Purge,
    }
}

fn shot_sample(sample: &hf_capture::Sample) -> ShotSample {
    ShotSample {
        t_s: sample.t_ms as f32 / 1000.0,
        mode: match sample.mode {
            SampleMode::ThermalPreheat => ShotSampleMode::Preheat,
            SampleMode::Filling => ShotSampleMode::Filling,
            SampleMode::Preinfusion => ShotSampleMode::Preinfusion,
            SampleMode::Ramp => ShotSampleMode::Ramp,
            SampleMode::Infusion => ShotSampleMode::Infusion,
            SampleMode::Cooldown => ShotSampleMode::Cooldown,
            SampleMode::Purge => ShotSampleMode::Other,
        },
        pump_pct: sample.pump_pct_reported,
        pressure_valid: sample.flags & hf_capture::flags::PRESSURE_VALID != 0,
        pressure_bar: sample.pressure_bar,
        scale_present: sample.flags & hf_capture::flags::SCALE_PRESENT != 0,
        weight_g: sample.weight_g,
        volume_ml: sample.volume_ml,
        temperature_valid: sample.flags & hf_capture::flags::BOILER_VALID != 0,
        temperature_c: sample.boiler_temperature_c,
    }
}

/// Identifiant numérique d'un champ de configuration dans l'`arg16` du LOG
/// `CONFIG_REJECTED`. Un identifiant retiré reste réservé : il n'est jamais
/// réutilisé.
fn config_field_arg(field: Option<&str>) -> u16 {
    const FIELDS: &[(&str, u16)] = &[
        ("version", 1),
        // 2 à 12 : anciens réglages d'infusion (`brew.target_weight_g`,
        // `brew.target_time_s`, `brew.pump_pct`, `preinfusion.*`,
        // `rampdown.*`), retirés ou passés au profil.
        ("purge.pump_pct", 13),
        ("purge.max_s", 14),
        // 15 : ancien réglage `ui.dim_after_s`, retiré.
        ("ui.standby_after_s", 16),
        // 17 : ancienne liste `profiles`, retirée.
        ("brew", 18),
        // 19, 20 : anciennes sections `preinfusion` et `rampdown`, retirées.
        ("purge", 21),
        ("ui", 22),
        // 23 à 27 : anciens réglages `filling.*` et `brew.target_pressure_bar`,
        // passés au profil.
        ("heating.enabled", 28),
        // 29 : ancien `heating.brew_temperature_c`, passé au profil.
        ("heating", 30),
        ("heating.brew_preheat_time_s", 31),
        // 32 à 34 : anciens `active_profile`, `brew.stop_lead_g` et
        // `brew.target_flow_g_s`, retirés ou passés au profil.
        ("brew.pump_max_pct", 35),
        ("profile", 36),
        // 64 à 191 : anciens champs `profiles[i].champ`, retirés.
    ];
    let Some(field) = field else {
        return 0;
    };
    FIELDS
        .iter()
        .find(|(name, _)| *name == field)
        .map_or(0, |(_, id)| *id)
}

// --- Le cœur ------------------------------------------------------------------------

/// Voir la documentation du module.
pub struct Core<S: ConfigStore> {
    /// Stockage NVS de la configuration.
    pub store: S,
    /// Journal des derniers événements (page de service).
    pub events: EventLog,
    config: ConfigManager,
    load_report: LoadReport,
    clock: Clock,
    snapshot: Snapshot,
    t: Timestamps,
    thermal: Controller,
    last_heating_power_send_us: i64,
    last_thermal_step_us: i64,
    last_heating_power_sent: u16,
    flow_history: Vec<FlowSample>,
    profile: TelemetryProfile,
    profile_dirty: bool,
    last_request_us: i64,
    machine: Machine,
    last_cycle_set_us: i64,
    cycle_set_on: bool,
    /// Dernière commande de pompe envoyée par le cycle.
    last_cycle_set_pct: u8,
    shot_start_unix_s: i64,
    shot_summary_pending: bool,
    hf: Capture,
    guided: Guided,
    /// Déroulé du guide attaché à la capture HF de l'infusion qu'il a lancée.
    hf_session: Option<Session>,
    shot_builder: ShotSummaryBuilder,
    last_shot: LastShot,
    scace_centi_c: i16,
    flash_active: bool,
    pending_flash: Option<PendingFlash>,
    last_ota_confirm_us: i64,
    presence: Presence,
    ble_active: bool,
    scale_writable: bool,
    cell: CellScale,
    credentials_present: bool,
    wifi_enabled: bool,
    last_radio: Option<RadioRequest>,
    steam: Option<Steam>,
    out: Vec<Output>,
}

/// Mode vapeur en cours.
#[derive(Debug, Clone, Copy)]
struct Steam {
    /// Consigne à la sonde NTC, sans l'offset de l'infusion.
    target_sensor_c: f32,
    /// Sortie automatique, horloge monotone.
    expires_us: i64,
}

impl<S: ConfigStore> Core<S> {
    /// Crée le cœur : charge la configuration (migrations, normalisation),
    /// publie l'événement `Boot` et prépare le tampon de capture HF.
    ///
    /// Les identifiants Wi-Fi ne sont pas connus ici : l'appelant les lit en
    /// NVS puis appelle [`Core::set_credentials_present`], ce qui émet la
    /// première [`Output::Radio`].
    pub fn new(mut store: S, clock: Clock) -> Self {
        let (config, load_report) = ConfigManager::init(&mut store);
        let calibration = Calibration::decode(store.read_scale_calibration().as_deref());
        let mut core = Self {
            store,
            events: EventLog::new(),
            config,
            load_report,
            clock,
            snapshot: Snapshot::default(),
            t: Timestamps::default(),
            thermal: Controller::new(),
            last_heating_power_send_us: 0,
            last_thermal_step_us: 0,
            last_heating_power_sent: 0,
            flow_history: Vec::with_capacity(FLOW_HISTORY_CAPACITY),
            profile: TelemetryProfile::Idle,
            profile_dirty: true,
            last_request_us: 0,
            machine: Machine::new(),
            last_cycle_set_us: 0,
            cycle_set_on: false,
            last_cycle_set_pct: 0,
            shot_start_unix_s: 0,
            shot_summary_pending: false,
            hf: Capture::new(),
            guided: Guided::new(),
            hf_session: None,
            shot_builder: ShotSummaryBuilder::new(),
            last_shot: LastShot::default(),
            scace_centi_c: 0,
            flash_active: false,
            pending_flash: None,
            last_ota_confirm_us: 0,
            presence: Presence::new(clock.mono_us),
            ble_active: false,
            scale_writable: true,
            cell: CellScale::new(calibration),
            credentials_present: true,
            wifi_enabled: true,
            last_radio: None,
            steam: None,
            out: Vec::new(),
        };
        core.hf
            .samples
            .reserve_exact(usize::from(hf_capture::CAPACITY));
        core.snapshot.screen_version_major = FIRMWARE_VERSION.major;
        core.snapshot.screen_version_minor = FIRMWARE_VERSION.minor;
        core.snapshot.screen_version_patch = FIRMWARE_VERSION.patch;
        core.snapshot.wifi_enabled = true;
        core.snapshot.ble_enabled = true;
        core.events
            .push(EventKind::Boot, (clock.mono_us / 1000) as u32);
        // Annonce notre identité au boot ; le PONG qui suit valide aussi une
        // image OTA des capteurs en attente.
        core.send_ping();
        core
    }

    /// Ce que le chargement de la configuration a trouvé (migration,
    /// normalisation, échec d'écriture).
    pub fn load_report(&self) -> LoadReport {
        self.load_report
    }

    /// Sorties produites depuis le dernier appel.
    pub fn drain_outputs(&mut self) -> Vec<Output> {
        core::mem::take(&mut self.out)
    }

    fn enter(&mut self, clock: Clock) {
        self.clock = clock;
        let known = clock.wall_unix_s.is_some();
        if known && !self.snapshot.time_known {
            self.events.push(EventKind::TimeKnown, self.uptime_ms());
        }
        self.snapshot.time_known = known;
    }

    fn now(&self) -> i64 {
        self.clock.mono_us
    }

    fn now_ms(&self) -> u64 {
        (self.clock.mono_us / 1000) as u64
    }

    fn uptime_ms(&self) -> u32 {
        (self.clock.mono_us / 1000) as u32
    }

    // --- Émission CAN ---------------------------------------------------------------

    fn emit(&mut self, message: Message) {
        self.out.push(Output::Can(message.encode()));
    }

    fn send_log(&mut self, code: LogCode, severity: LogSeverity, arg16: u16, arg32: u32) {
        let message = Message::Log(LogPayload {
            code: code as u8,
            severity: severity as u8,
            arg16,
            arg32,
        });
        self.out.push(Output::Can(
            message.encode_routed(Node::Screen, Dest::Broadcast),
        ));
    }

    fn identity(&self) -> NodeIdentityPayload {
        can_link::identity(FIRMWARE_VERSION, (self.now() / 1_000_000) as u32)
    }

    fn send_ping(&mut self) {
        let identity = self.identity();
        self.emit(Message::Ping(identity));
    }

    fn send_pong(&mut self) {
        let identity = self.identity();
        self.emit(Message::Pong(identity));
    }

    fn send_request(&mut self, target: MessageType, period_ms: u16) {
        self.emit(Message::ReqStatus(ReqStatusPayload::new(target, period_ms)));
    }

    fn send_set(&mut self, pump_pct: u8, ttl_ms: u16, origin: Origin) {
        if pump_pct > 0 {
            self.begin_hf_capture(origin, pump_pct);
            self.set_telemetry_profile(TelemetryProfile::Active);
        } else {
            self.note_hf_capture_stop_request();
        }
        self.emit(Message::Set(SetPayload { pump_pct, ttl_ms }));
    }

    fn send_maintenance_valve(&mut self, open: bool) {
        // Durée accordée à chaque appui : le plafond protocolaire, sans
        // renouvellement.
        self.emit(Message::MaintenanceValve(MaintenanceValvePayload {
            open,
            duration_ms: if open {
                protocol::messages::MAINTENANCE_VALVE_MAX_MS
            } else {
                0
            },
        }));
    }

    fn send_heating(&mut self, on: bool, duration_ms: u16) {
        self.emit(Message::SetHeating(SetHeatingPayload { on, duration_ms }));
    }

    fn send_heating_power(&mut self, power_permille: u16, restart_window: bool) {
        self.emit(Message::SetHeatingPower(SetHeatingPowerPayload {
            power_permille,
            lease_ms: HEATING_POWER_LEASE_MS,
            restart_window,
        }));
    }

    // --- Profil de télémétrie ----------------------------------------------------

    fn set_telemetry_profile(&mut self, profile: TelemetryProfile) {
        if self.profile != profile {
            self.profile = profile;
            self.profile_dirty = true;
        }
        // La balance suffit à une cadence sobre au repos ; pendant un cycle,
        // chaque notification est publiée plutôt qu'un échantillon par
        // seconde.
        let active = profile == TelemetryProfile::Active;
        if active != self.ble_active {
            self.ble_active = active;
            self.out.push(Output::Ble(BleCommand::SetActive(active)));
        }
    }

    fn capture_profile(&self) -> TelemetryProfile {
        if self.flash_active {
            TelemetryProfile::Suspended
        } else if self.machine.active() || self.hf.active || self.guided.active() {
            TelemetryProfile::Active
        } else {
            TelemetryProfile::Idle
        }
    }

    // --- Capture HF ----------------------------------------------------------------

    fn begin_hf_capture(&mut self, origin: Origin, pump_pct: u8) -> bool {
        let config = self.config.get();
        let profile = config.profile.clone();
        let preheat_s = if config.heating_enabled {
            config.brew_preheat_time_s
        } else {
            0.0
        };
        let mut started = false;
        if !self.hf.active || self.hf.cooldown {
            if self.hf.cooldown && self.shot_summary_pending {
                self.remember_completed_shot();
                self.shot_summary_pending = false;
            }
            let now = self.now();
            let started_unix = if self.snapshot.time_known {
                self.clock.wall_unix_s.unwrap_or(0)
            } else {
                0
            };
            let enclosure_fresh = self.snapshot.enclosure_valid
                && freshness(self.t.enclosure_received_us, 1000, now) == Freshness::Fresh;
            let enclosure = enclosure_fresh.then_some(hf_capture::Enclosure {
                temperature_c: self.snapshot.enclosure_temperature_c,
                humidity_pct: self.snapshot.enclosure_humidity_pct,
            });
            // Le premier échantillon ne porte que les conversions reçues
            // depuis le début de la capture.
            self.cell.take_interval();
            let capture = &mut self.hf;
            capture.samples.clear();
            capture.origin = origin;
            capture.started_at_us = now;
            capture.ended_at_us = 0;
            capture.started_at_unix_s = started_unix;
            capture.ended_at_unix_s = 0;
            capture.next_sample_us = now;
            capture.cooldown_ends_at_us = 0;
            capture.volume_ml_reference = 0.0;
            capture.pump_displaced_ml_reference = 0.0;
            capture.dropped_samples = 0;
            capture.pump_pct_commanded = pump_pct;
            capture.active = true;
            capture.complete = false;
            capture.actuator_seen_on = false;
            capture.cooldown = false;
            // Le profil de l'infusion est celui du départ, même s'il change
            // ensuite.
            capture.profile = (origin == Origin::Brew).then_some(profile);
            capture.enclosure = enclosure;
            self.hf_session = None;
            self.snapshot.capture_cooldown = false;
            // Seule une infusion a un résumé ; une purge ou une commande de
            // banc l'efface pour que l'écran ne montre pas un cycle étranger.
            if origin == Origin::Brew {
                self.shot_builder.reset(preheat_s);
            } else {
                self.shot_builder.clear();
            }
            self.snapshot.shot = *self.shot_builder.summary();
            self.snapshot.shot_start_unix_s = started_unix;
            started = true;
        } else if self.hf.active {
            self.hf.pump_pct_commanded = pump_pct;
        }
        started
    }

    fn note_hf_capture_stop_request(&mut self) {
        if self.hf.active {
            self.hf.pump_pct_commanded = 0;
        }
    }

    fn start_cooldown(&mut self, now: i64) {
        let cooldown_us = if self.hf.origin == Origin::Brew {
            hf_capture::BREW_COOLDOWN_US
        } else {
            hf_capture::OTHER_COOLDOWN_US
        };
        self.hf.cooldown = true;
        self.hf.cooldown_ends_at_us = now + cooldown_us;
        self.snapshot.capture_cooldown = true;
    }

    fn finish_hf_capture_without_pump(&mut self) {
        let now = self.now();
        if self.hf.active && !self.hf.cooldown && !self.hf.actuator_seen_on {
            self.start_cooldown(now);
        }
    }

    /// Cellule de charge d'abord, puis Acaia connectée et fraîche.
    fn scale_source(&self, now: i64) -> ScaleSource {
        if self.t.cell_received_us != 0 && now - self.t.cell_received_us <= SCALE_PRESENT_MS * 1000
        {
            ScaleSource::Cell
        } else if self.snapshot.scale_connected
            && self.t.scale_received_us != 0
            && now - self.t.scale_received_us <= SCALE_PRESENT_MS * 1000
        {
            ScaleSource::Acaia
        } else {
            ScaleSource::None
        }
    }

    fn scale_present_raw(&self, now: i64) -> bool {
        self.scale_source(now) != ScaleSource::None
    }

    fn tick_hf_capture(&mut self) {
        let now = self.now();
        if !self.hf.active {
            return;
        }
        if self.hf.cooldown && now >= self.hf.cooldown_ends_at_us {
            self.hf.active = false;
            self.hf.complete = true;
            self.hf.cooldown = false;
            self.hf.ended_at_us = self.hf.cooldown_ends_at_us;
            self.hf.ended_at_unix_s = if self.snapshot.time_known {
                self.clock.wall_unix_s.unwrap_or(0)
            } else {
                0
            };
            self.snapshot.capture_cooldown = false;
            if self.shot_summary_pending {
                self.remember_completed_shot();
                self.shot_summary_pending = false;
            }
            let profile = self.capture_profile();
            self.set_telemetry_profile(profile);
            return;
        }
        if !HF_CAPTURE_SCHEDULE.due(now, self.hf.next_sample_us) {
            return;
        }
        self.hf.next_sample_us = HF_CAPTURE_SCHEDULE.next(now, self.hf.next_sample_us);
        if self.hf.samples.len() == usize::from(hf_capture::CAPACITY) {
            self.hf.dropped_samples = self.hf.dropped_samples.saturating_add(1);
            return;
        }
        let s = self.snapshot;
        // La référence est prise avec le premier échantillon, plutôt qu'au
        // début de la capture : le premier volume exporté est donc toujours
        // exactement nul.
        if self.hf.samples.is_empty() {
            self.hf.volume_ml_reference = s.volume_ml;
            self.hf.pump_displaced_ml_reference = s.pump_displaced_ml;
        }
        let scale_flag = self.scale_present_raw(now);
        let boiler_fresh = s.boiler_temperature_valid
            && freshness(self.t.boiler_received_us, BOILER_PAIR_PERIOD_MS as u16, now)
                == Freshness::Fresh;
        let mut flags = 0u8;
        if s.pressure_valid {
            flags |= hf_capture::flags::PRESSURE_VALID;
        }
        if s.flow_valid {
            flags |= hf_capture::flags::FLOW_VALID;
        }
        if scale_flag {
            flags |= hf_capture::flags::SCALE_PRESENT;
        }
        if boiler_fresh {
            flags |= hf_capture::flags::BOILER_VALID;
        }
        if s.heater_on {
            flags |= hf_capture::flags::HEATER_ON;
        }
        if s.pressure_a2_valid {
            flags |= hf_capture::flags::PRESSURE_A2_READ;
        }
        if scace::is_valid(s.scace_connected, self.t.scace_received_us, now) {
            flags |= hf_capture::flags::SCACE_VALID;
        }
        let weight_stats = if self.scale_source(now) == ScaleSource::Cell {
            self.cell.take_interval()
        } else {
            self.cell.take_interval();
            None
        };
        let silent = self.t.last_flow_edge_received_us == 0
            || now - self.t.last_flow_edge_received_us > FLOW_SILENCE_MS * 1000;
        let sample = hf_capture::Sample {
            t_ms: ((now - self.hf.started_at_us) / 1000) as u32,
            pressure_raw: s.pressure_raw,
            xdb401_temperature_raw: s.xdb401_temperature_raw,
            boiler_ntc_a0_raw: s.boiler_ntc_a0_raw,
            boiler_ntc_a1_raw: s.boiler_ntc_a1_raw,
            pressure_a2_raw: s.pressure_a2_raw,
            scace_centi_c: self.scace_centi_c,
            boiler_temperature_age_ms: age_ms(self.t.boiler_received_us, now),
            flow_pulse_count: s.flow_pulse_count,
            flow_last_edge_age_ms: age_ms(self.t.last_flow_edge_received_us, now),
            pressure_bar: s.pressure_bar,
            xdb401_temperature_c: s.xdb401_temperature_c,
            boiler_temperature_c: s.boiler_temperature_c,
            heating_power_pct: s.heating_power_pct,
            volume_ml: s.volume_ml - self.hf.volume_ml_reference,
            flow_ml_s: if silent { 0.0 } else { s.flow_ml_s },
            weight_g: s.weight_g,
            weight_mean_g: weight_stats.map_or(0.0, |w| w.mean_g),
            weight_std_g: weight_stats.map_or(0.0, |w| w.std_g),
            weight_conversions: weight_stats.map_or(0, |w| w.conversions.min(255) as u8),
            pump_pct_commanded: self.hf.pump_pct_commanded,
            pump_pct_reported: s.pump_pct,
            pump_rpm: s.pump_rpm,
            pump_displaced_ml: s.pump_displaced_ml - self.hf.pump_displaced_ml_reference,
            pressure_setpoint_bar: self.machine.pressure_setpoint_bar(),
            flow_setpoint_ml_s: self.machine.flow_setpoint_ml_s(),
            regulation: self.machine.regulation(),
            cup_flow_centi_g_s: hf_capture::cup_flow_centi_g_s(self.machine.cup_flow_g_s()),
            mode: if self.hf.cooldown {
                SampleMode::Cooldown
            } else {
                sample_mode(&self.machine)
            },
            // Les gouttes de la récupération sont hors phases, même si le
            // moteur garde sa dernière phase.
            phase_index: if self.hf.cooldown {
                None
            } else {
                playing_phase(&self.machine)
            },
            flags,
        };
        self.hf.samples.push(sample);
        if self.hf.origin == Origin::Brew {
            self.shot_builder.add(&shot_sample(&sample));
            self.snapshot.shot = *self.shot_builder.summary();
        }
    }

    // --- Dernière infusion -----------------------------------------------------------

    fn remember_completed_shot(&mut self) {
        use machine::StopReason;
        if self.machine.state() != machine::State::Finished
            || self.machine.stop_reason() == StopReason::PurgeReleased
            || self.machine.stop_reason() == StopReason::PurgeTimeout
        {
            return;
        }
        let weight = self.snapshot.weight_g - self.machine.starting_weight_g();
        let duration = self.machine.elapsed_ms(self.now_ms());
        self.last_shot = LastShot {
            available: true,
            weight_g: weight,
            duration_ms: duration,
            flow_ml_s: self.snapshot.flow_ml_s,
            unix_s: self.shot_start_unix_s,
        };
        self.snapshot.last_shot_available = true;
        self.snapshot.last_shot_weight_g = weight;
        self.snapshot.last_shot_duration_ms = duration;
        self.snapshot.last_shot_flow_ml_s = self.snapshot.flow_ml_s;
        self.snapshot.last_shot_unix_s = self.shot_start_unix_s;
    }

    fn defer_completed_shot(&mut self) {
        use machine::StopReason;
        if self.machine.state() == machine::State::Finished
            && self.machine.stop_reason() != StopReason::PurgeReleased
            && self.machine.stop_reason() != StopReason::PurgeTimeout
        {
            self.shot_summary_pending = true;
        }
    }

    fn finalize_pending_shot(&mut self) {
        if !self.shot_summary_pending {
            return;
        }
        self.remember_completed_shot();
        self.shot_summary_pending = false;
    }

    fn update_cycle_snapshot(&mut self) {
        let now_ms = self.now_ms();
        self.snapshot.cycle_state = cycle_state(&self.machine);
        let playing = playing_phase(&self.machine);
        self.snapshot.phase_index = playing;
        self.snapshot.phase_name = PhaseName::new(if playing.is_some() {
            self.machine.phase_name()
        } else {
            ""
        });
        self.snapshot.cycle_elapsed_ms = self.machine.elapsed_ms(now_ms);
        self.snapshot.cycle_phase_elapsed_ms = self.machine.phase_elapsed_ms(now_ms);
        self.snapshot.cycle_start_weight_g = self.machine.starting_weight_g();
        self.snapshot.cycle_weight_goal = self.machine.weight_goal();
    }

    // --- Pas de la tâche de télémétrie ---------------------------------------------

    /// Pas périodique (toutes les [`TELEMETRY_TICK_MS`] ms) : renouvelle les
    /// demandes de STATUS, entretient la présence, confirme l'image OTA des
    /// capteurs, expire la demande de chauffe, fait avancer le cycle, la
    /// régulation de chauffe et la capture HF.
    pub fn tick(&mut self, clock: Clock) {
        self.enter(clock);
        let now = self.now();
        if self.profile_dirty || now - self.last_request_us >= 1000 * 1000 {
            let p = periods_for(self.profile);
            self.send_request(MessageType::StatusFlow, p.flow);
            self.send_request(MessageType::StatusPump, p.pump);
            self.send_request(MessageType::StatusActuators, p.actuators);
            self.send_request(MessageType::StatusHeating, HEATING_STATUS_PERIOD_MS);
            self.send_request(MessageType::StatusPressure, PRESSURE_STATUS_PERIOD_MS);
            self.send_request(MessageType::StatusEnclosure, ENCLOSURE_STATUS_PERIOD_MS);
            self.send_request(MessageType::StatusScale, SCALE_STATUS_PERIOD_MS);
            self.profile_dirty = false;
            self.last_request_us = now;
        }
        let presence = self.presence.tick(now);
        if presence.send_ping {
            self.send_ping();
        }
        if presence.lost {
            self.send_log(LogCode::PresenceLost, LogSeverity::Warn, 0, 0);
            self.events
                .push(EventKind::CanPresenceLost, self.uptime_ms());
        }

        let s = self.snapshot_now();
        let confirm = OtaConfirmState {
            sensors_alive: s.sensors_alive,
            sensors_version: protocol::Version::new(
                s.sensors_version_major,
                s.sensors_version_minor,
                s.sensors_version_patch,
            ),
            actuators_fresh: s.actuators_freshness == Freshness::Fresh,
            heating_fresh: s.heating_freshness == Freshness::Fresh,
            valve_open: s.valve_open,
            pump_pct: s.pump_pct,
            heater_on: s.heater_on,
            heating_power_capable: s.heating_power_capable,
            heating_power_accepted_permille_nonzero: s.heating_power_accepted_pct > 0.0,
            heating_lease_remaining_ms: s.heating_lease_remaining_ms,
        };
        if now - self.last_ota_confirm_us >= can_link::OTA_CONFIRM_PERIOD_US && confirm.ready() {
            self.emit(Message::ConfirmSensorsOta(
                ConfirmSensorsOtaPayload::default(),
            ));
            self.last_ota_confirm_us = now;
        }

        if self.t.heating_deadline_us != 0
            && (now >= self.t.heating_deadline_us
                || self.t.heating_received_us == 0
                || now - self.t.heating_received_us > 750 * 1000)
        {
            self.t.heating_deadline_us = 0;
            self.snapshot.heating_requested = false;
            self.send_heating(false, 0);
        }
        if self.cell.measuring() && self.scale_source(now) != ScaleSource::Cell {
            self.cell.cancel_lost();
        }
        self.tick_machine();
        self.tick_steam();
        self.tick_thermal();
        self.tick_guided();
        self.tick_hf_capture();
    }

    fn tick_machine(&mut self) {
        let now = self.now();
        let now_ms = self.now_ms();
        let input = self.machine_input(now);
        let was_active = self.machine.active();
        let output = self.machine.tick(now_ms, &input);
        let active = self.machine.active();
        let mut stop_reason = machine::StopReason::None;
        if was_active && !active {
            self.defer_completed_shot();
            stop_reason = self.machine.stop_reason();
        }
        self.update_cycle_snapshot();
        let mut send = false;
        // Le bail se renouvelle toutes les 100 ms ; une commande qui change
        // part tout de suite, sans attendre ce renouvellement : pendant la
        // montée en pression, chaque milliseconde de retard se paie en
        // dépassement.
        let command_changed = active && output.pump_pct != self.last_cycle_set_pct;
        if (active && (now - self.last_cycle_set_us >= 100_000 || command_changed))
            || (!active && self.cycle_set_on)
        {
            self.last_cycle_set_us = now;
            self.cycle_set_on = active;
            self.last_cycle_set_pct = output.pump_pct;
            send = true;
        }
        let capture_active = self.hf.active;
        let origin = if self.machine.state() == machine::State::Purge {
            Origin::Purge
        } else {
            Origin::Brew
        };
        if was_active && !active {
            let purge = stop_reason == machine::StopReason::PurgeReleased
                || stop_reason == machine::StopReason::PurgeTimeout;
            self.send_log(
                if purge {
                    LogCode::PurgeStopped
                } else {
                    LogCode::BrewStopped
                },
                LogSeverity::Info,
                stop_reason as u16,
                0,
            );
        }
        if send {
            self.send_set(output.pump_pct, output.ttl_ms, origin);
        }
        let profile = if self.flash_active {
            TelemetryProfile::Suspended
        } else if active || capture_active || self.guided.active() {
            TelemetryProfile::Active
        } else {
            TelemetryProfile::Idle
        };
        self.set_telemetry_profile(profile);
    }

    fn machine_input(&self, now: i64) -> machine::Input {
        // `scale_present` du snapshot est dérivé à la lecture ; les actions de
        // la machine lisent l'état brut et appliquent la même règle, sinon un
        // cycle démarré juste après une mesure de balance s'arrêterait aussitôt
        // pour balance perdue. La boucle PI peut tenir la dernière pression valide pendant
        // une brève erreur I2C, jamais au-delà de 300 ms.
        let pressure_fresh =
            self.t.pressure_last_valid_us != 0 && now - self.t.pressure_last_valid_us <= 300 * 1000;
        let control_flow = self.control_flow_ml_s(now);
        machine::Input {
            weight_g: self.snapshot.weight_g,
            scale_present: self.scale_present_raw(now),
            pressure_bar: self.snapshot.pressure_bar,
            pressure_valid: pressure_fresh,
            pressure_sample_ms: (self.t.pressure_last_valid_us / 1000) as u64,
            flow_ml_s: control_flow.unwrap_or(0.0),
            flow_valid: control_flow.is_some(),
            volume_ml: self.snapshot.volume_ml,
        }
    }

    /// Débit des [`CONTROL_FLOW_PULSES`] dernières impulsions de l'écoulement
    /// en cours, borné par le temps écoulé depuis la dernière : sans nouvelle
    /// impulsion, moins d'une impulsion est passée depuis. `None` avant que
    /// l'écoulement en compte assez.
    fn control_flow_ml_s(&self, now: i64) -> Option<f32> {
        let latest = *self.flow_history.last()?;
        let anchor = self
            .flow_history
            .iter()
            .rev()
            .find(|s| latest.pulses.wrapping_sub(s.pulses) >= CONTROL_FLOW_PULSES)?;
        let delta_ms = latest.edge_ms.wrapping_sub(anchor.edge_ms);
        if delta_ms == 0 {
            return None;
        }
        let ml_per_pulse = 1000.0 / calibration::FLOW_PULSES_PER_LITER;
        let pulses = latest.pulses.wrapping_sub(anchor.pulses) as f32;
        let rate = pulses * ml_per_pulse * 1000.0 / f32::from(delta_ms);
        let since_edge_s = (now - self.t.last_flow_edge_received_us) as f32 / 1_000_000.0;
        Some(if since_edge_s > 0.0 {
            rate.min(ml_per_pulse / since_edge_s)
        } else {
            rate
        })
    }

    fn tick_thermal(&mut self) {
        let now = self.now();
        if now - self.last_thermal_step_us < 250 * 1000 {
            return;
        }
        self.last_thermal_step_us = now;
        let config = self.config.get();
        let s = self.snapshot_now();
        // En vapeur, la consigne est donnée à la sonde : le régulateur la
        // reçoit dans son domaine, offset de l'infusion retranché.
        let (target_c, steam) = match self.steam {
            Some(steam) => (
                calibration::boiler_user_temperature_c(steam.target_sensor_c),
                true,
            ),
            None => (config.brew_temperature_c(), false),
        };
        // Le mode de chauffe suit la nature de la phase : l'eau de
        // remplissage et de pré-infusion se chauffe au débit, celle de la
        // montée et de l'infusion rembourse aussi la précharge.
        let in_phase = self.machine.state() == machine::State::Phases;
        let mode = match s.cycle_state {
            _ if steam => thermal::Mode::Steam,
            CycleState::ThermalPreheat => thermal::Mode::ThermalPreheat,
            CycleState::Purge => thermal::Mode::Purge,
            _ if !in_phase => thermal::Mode::Idle,
            _ => match self.machine.kind() {
                Some(brew::Kind::Filling | brew::Kind::Preinfusion) => thermal::Mode::Brew,
                Some(brew::Kind::Ramp | brew::Kind::Brew) => thermal::Mode::Infusion,
                None => thermal::Mode::Idle,
            },
        };
        let can_heat = config.heating_enabled
            && !self.flash_active
            && self.pending_flash.is_none()
            && !s.heating_requested
            && !s.lockout
            && s.sensors_alive
            && s.heating_power_capable
            && s.heating_freshness == Freshness::Fresh;
        let flowmeter_fresh = s.flow_valid
            && s.flow_freshness == Freshness::Fresh
            && s.actuators_freshness == Freshness::Fresh;
        let flowmeter_live = flowmeter_fresh && s.pump_pct > 0;
        let flow_recent = s.flow_last_edge_age_ms <= 500;
        // Une phase sans impulsion récente du Digmesa (pause de pré-infusion,
        // phase pompe arrêtée) n'a pas de débit : il est nul et non inconnu,
        // la chauffe ne s'avance pas dans de l'eau immobile. Hors des phases,
        // le repli à 45 % couvre un débitmètre muet pendant l'écoulement.
        let paused = in_phase && flowmeter_fresh && !flow_recent;
        // Au début du remplissage, tant que le débit n'est pas lu, l'eau entre
        // déjà : la chauffe reste au plafond au lieu de tomber au repli. Une
        // phase de remplissage pompe arrêtée n'en fait pas partie.
        let starting = s.cycle_state == CycleState::Filling
            && self.machine.regulation() != machine::Regulation::Off
            && !self.flow_measured(now);
        let output = self.thermal.step(
            now_ms_of(now),
            s.boiler_temperature_c,
            target_c,
            s.boiler_temperature_valid && s.boiler_temperature_freshness == Freshness::Fresh,
            can_heat,
            mode,
            if starting {
                Flow::STARTING
            } else {
                Flow::new(
                    if paused { 0.0 } else { s.flow_ml_s },
                    (flowmeter_live && flow_recent) || paused,
                )
            },
        );
        self.snapshot.heating_power_pct = f32::from(output.power_permille) / 10.0;
        self.snapshot.brew_temperature_ready = output.ready && !steam;
        // Le drapeau de nouvelle période n'est envoyé qu'à un module qui
        // l'annonce : un module plus ancien rejetterait la trame de 5 octets.
        // Perdu, il laisse seulement le comportement antérieur (attente de la
        // période suivante).
        let restart_window = output.restart_window && s.heating_window_restart_capable;
        if (output.power_permille != self.last_heating_power_sent
            || restart_window
            || (output.power_permille > 0 && now - self.last_heating_power_send_us >= 500 * 1000))
            && s.sensors_alive
            && s.heating_power_capable
        {
            self.send_heating_power(output.power_permille, restart_window);
            self.last_heating_power_sent = output.power_permille;
            self.last_heating_power_send_us = now;
        }
    }

    // --- Entrées : CAN --------------------------------------------------------------

    /// Trame reçue du bus (ou du pont série). Seules celles émises par les
    /// capteurs et adressées à l'écran ou en broadcast comptent ; toute trame
    /// attribuable aux capteurs entretient la présence, y compris un type
    /// futur que cette image ne comprend pas.
    pub fn on_can_frame(&mut self, clock: Clock, frame: &Frame) {
        self.enter(clock);
        let inbound = can_link::classify(frame);
        if inbound == Inbound::Ignored {
            return;
        }
        self.mark_presence();
        let message = match inbound {
            Inbound::Message(message) => message,
            Inbound::Malformed { message_type } => {
                // Un PING illisible reçoit quand même un PONG, comme le C++.
                if message_type == MessageType::Ping {
                    self.send_pong();
                }
                return;
            }
            _ => return,
        };
        match message {
            Message::Ping(identity) => {
                self.on_pong_identity(&identity);
                self.send_pong();
            }
            // DLC 0 reste le format des images antérieures à v0.2.30.
            Message::PingLegacy => self.send_pong(),
            Message::Pong(identity) => {
                if frame.len == 8 && frame.data[0] == Node::Sensors as u8 {
                    self.presence.note_roundtrip();
                    self.on_pong_identity(&identity);
                }
            }
            Message::StatusPressure(payload) => self.on_status_pressure(&payload),
            Message::StatusFlow(payload) => self.on_status_flow(&payload),
            Message::StatusPump(payload) => self.on_status_pump(&payload),
            Message::StatusActuators(payload) => self.on_status_actuators(&payload),
            Message::StatusHeating(payload) => self.on_status_heating(&payload),
            Message::StatusEnclosure(payload) => self.on_status_enclosure(&payload),
            Message::StatusScale(payload) => self.on_status_scale(&payload),
            Message::Log(payload) => self.on_log(&payload),
            Message::FlashCtrl(payload) => self.out.push(Output::SensorsFlashCtrl(payload)),
            _ => {}
        }
    }

    fn mark_presence(&mut self) {
        let now = self.now();
        if self.presence.mark(now) {
            self.send_log(LogCode::PresenceRestored, LogSeverity::Info, 0, 0);
            self.events
                .push(EventKind::CanPresenceRestored, self.uptime_ms());
        }
    }

    /// Un PONG des capteurs n'a pas à être confirmé par le même identifiant :
    /// il faut seulement que le nœud annoncé soit les capteurs.
    fn on_pong_identity(&mut self, identity: &NodeIdentityPayload) {
        let Some(version) = can_link::sensors_identity(identity) else {
            return;
        };
        let now = self.now();
        self.t.last_sensors_message_us = now;
        if identity.uptime_s < self.snapshot.sensors_uptime_s
            || !heating_protocol_supported(version.major, version.minor, version.patch)
        {
            self.t.heating_received_us = 0;
            self.snapshot.heating_capable = false;
            self.snapshot.heating_power_capable = false;
            self.snapshot.heating_window_restart_capable = false;
            self.snapshot.heater_on = false;
            self.snapshot.heating_power_accepted_pct = 0.0;
            self.snapshot.heating_lease_remaining_ms = 0;
        }
        self.snapshot.sensors_version_major = version.major;
        self.snapshot.sensors_version_minor = version.minor;
        self.snapshot.sensors_version_patch = version.patch;
        self.snapshot.sensors_uptime_s = identity.uptime_s;
        self.t.sensors_identity_received_us = now;
    }

    /// Sonde de pression sur J10 des capteurs : code ADS1115 brut, même
    /// pleine échelle que l'A2 de l'écran, donc même calibration. Une valeur
    /// invalide garde la dernière pression lisible sans la rajeunir.
    fn on_status_pressure(&mut self, payload: &protocol::messages::StatusPressurePayload) {
        let now = self.now();
        self.t.last_sensors_message_us = now;
        self.t.pressure_received_us = now;
        let valid = payload.flags & 0x01 != 0;
        self.snapshot.pressure_valid = valid;
        if valid {
            // Les capteurs ne valident que des codes de 2400 à 20800.
            let code = i16::try_from(payload.pressure_raw).unwrap_or(i16::MAX);
            self.snapshot.pressure_bar = ntc::pressure_bar_from_a2(code);
            self.t.pressure_last_valid_us = now;
        }
        self.snapshot.pressure_raw = payload.pressure_raw;
        self.snapshot.temperature_raw = payload.temperature_raw;
        self.snapshot.xdb401_temperature_raw = payload.temperature_raw;
    }

    /// Comme le SHT40 : une lecture invalide invalide la mesure sans rajeunir
    /// l'ancienne.
    fn on_status_enclosure(&mut self, payload: &protocol::messages::StatusEnclosurePayload) {
        let now = self.now();
        self.t.last_sensors_message_us = now;
        let valid = payload.flags & protocol::messages::StatusEnclosurePayload::FLAG_VALID != 0;
        self.snapshot.sensors_enclosure_valid = valid;
        if valid {
            self.snapshot.sensors_enclosure_temperature_c = payload.temperature_c();
            self.t.sensors_enclosure_received_us = now;
        }
    }

    /// Une conversion de la cellule de charge. Sans NAU, les capteurs ne
    /// publient qu'une trame flags=0 par seconde : elle n'annonce pas la
    /// cellule.
    fn on_status_scale(&mut self, payload: &protocol::messages::StatusScalePayload) {
        use protocol::messages::StatusScalePayload as P;
        let now = self.now();
        self.t.last_sensors_message_us = now;
        let valid = payload.flags & P::FLAG_VALID != 0;
        let saturated = payload.flags & P::FLAG_SATURATED != 0;
        if valid {
            self.t.cell_received_us = now;
        }
        let done = self
            .cell
            .on_sample(payload.raw, payload.sequence, valid, saturated);
        if valid {
            let weight_g = self.cell.smoothed_weight_g();
            self.snapshot.weight_g = weight_g;
            self.guided.on_weight(now, weight_g);
        }
        if let Some(calibration) = done {
            self.persist_scale_calibration(calibration);
        }
    }

    fn persist_scale_calibration(&mut self, calibration: Calibration) {
        if !self.store.write_scale_calibration(&calibration.encode()) {
            self.cell.set_note(CalibrationNote::StorageFailed);
        }
    }

    fn on_status_flow(&mut self, payload: &protocol::messages::StatusFlowPayload) {
        let now = self.now();
        self.t.last_sensors_message_us = now;
        self.t.flow_received_us = now;
        self.snapshot.flow_valid = (payload.flags & 0x01) != 0;
        let changed = self.flow_history.is_empty()
            || payload.pulse_count != self.snapshot.flow_pulse_count
            || self
                .flow_history
                .last()
                .is_some_and(|last| payload.last_edge_ms != last.edge_ms);
        if !self.flow_history.is_empty() && payload.pulse_count < self.snapshot.flow_pulse_count {
            self.flow_history.clear(); // redémarrage du XIAO
        }
        if changed
            && self.t.last_flow_edge_received_us != 0
            && now - self.t.last_flow_edge_received_us > FLOW_RUN_GAP_MS * 1000
        {
            self.flow_history.clear();
        }
        self.snapshot.flow_pulse_count = payload.pulse_count;
        self.snapshot.volume_ml =
            payload.pulse_count as f32 * 1000.0 / calibration::FLOW_PULSES_PER_LITER;
        if changed {
            if self.flow_history.len() == FLOW_HISTORY_CAPACITY {
                self.flow_history.remove(0);
            }
            self.flow_history.push(FlowSample {
                pulses: payload.pulse_count,
                edge_ms: payload.last_edge_ms,
            });
            self.t.last_flow_edge_received_us = now;
            self.snapshot.flow_ml_s = self.compute_flow_ml_s();
        }
    }

    /// L'écoulement en cours a assez d'impulsions pour que son débit soit lu.
    fn flow_measured(&self, now: i64) -> bool {
        let recent = self.t.last_flow_edge_received_us != 0
            && now - self.t.last_flow_edge_received_us <= FLOW_RUN_GAP_MS * 1000;
        recent
            && match (self.flow_history.first(), self.flow_history.last()) {
                (Some(first), Some(last)) => {
                    last.pulses.wrapping_sub(first.pulses) >= FLOW_MIN_PULSES
                }
                _ => false,
            }
    }

    fn compute_flow_ml_s(&self) -> f32 {
        let count = self.flow_history.len();
        if count < 2 {
            return 0.0;
        }
        let latest = self.flow_history[count - 1];
        let mut anchor = None;
        for i in (0..count - 1).rev() {
            if latest.pulses.wrapping_sub(self.flow_history[i].pulses) >= FLOW_WINDOW_PULSES {
                anchor = Some(self.flow_history[i]);
                break;
            }
        }
        let first = self.flow_history[0];
        let anchor = anchor.or_else(|| {
            (latest.pulses.wrapping_sub(first.pulses) >= FLOW_MIN_PULSES).then_some(first)
        });
        let Some(anchor) = anchor else {
            return 0.0;
        };
        let delta_pulses = latest.pulses.wrapping_sub(anchor.pulses);
        let delta_ms = latest.edge_ms.wrapping_sub(anchor.edge_ms);
        if delta_ms == 0 {
            return 0.0;
        }
        // pulses/L ÷ ms : convertir d'abord les millisecondes en secondes,
        // puis les litres en millilitres. Le résultat est bien en ml/s.
        delta_pulses as f32 * 1_000_000.0
            / (calibration::FLOW_PULSES_PER_LITER * f32::from(delta_ms))
    }

    fn on_status_pump(&mut self, payload: &protocol::messages::StatusPumpPayload) {
        use protocol::messages::StatusPumpPayload as P;
        let now = self.now();
        self.t.last_sensors_message_us = now;
        self.t.pump_received_us = now;
        self.snapshot.pump_tach_pulses = payload.tach_pulses;
        self.snapshot.pump_rpm = payload.rpm;
        self.snapshot.pump_tach_seen = (payload.flags & P::FLAG_TACH_SEEN) != 0;
        self.snapshot.pump_fault = (payload.flags & P::FLAG_FAULT) != 0;
        self.snapshot.pump_dry = (payload.flags & P::FLAG_DRY) != 0;
        self.snapshot.pump_displaced_ml = payload.tach_pulses as f32
            / calibration::PUMP_TACH_PULSES_PER_TURN as f32
            * calibration::PUMP_ML_PER_TURN;
        self.snapshot.pump_displaced_ml_s =
            f32::from(payload.rpm) * calibration::PUMP_ML_PER_TURN / 60.0;
    }

    fn on_status_actuators(&mut self, payload: &protocol::messages::StatusActuatorsPayload) {
        use protocol::messages::StatusActuatorsPayload as P;
        let now = self.now();
        self.t.last_sensors_message_us = now;
        self.t.actuators_received_us = now;
        self.snapshot.valve_open = payload.valve_open;
        self.snapshot.pump_pct = payload.pump_pct;
        self.snapshot.lease_remaining_ms = payload.lease_remaining_ms;
        self.snapshot.continuous_on_ms = payload.continuous_on_ms;
        self.snapshot.lockout = (payload.flags & P::FLAG_LOCKOUT) != 0;
        self.snapshot.pump_ready = (payload.flags & P::FLAG_PUMP_READY) != 0
            && (payload.flags & P::FLAG_PUMP_PRESENT) != 0;
        self.snapshot.maintenance_valve_open =
            (payload.flags & P::FLAG_MAINTENANCE_VALVE_OPEN) != 0;
        self.snapshot.maintenance_valve_capable =
            (payload.flags & P::FLAG_MAINTENANCE_VALVE_CAPABLE) != 0;
        if self.hf.active && payload.pump_pct > 0 {
            self.hf.actuator_seen_on = true;
        }
        if self.hf.active && !self.hf.cooldown && self.hf.actuator_seen_on && payload.pump_pct == 0
        {
            self.start_cooldown(now);
        }
        let profile = self.capture_profile();
        self.set_telemetry_profile(profile);
    }

    fn on_status_heating(&mut self, payload: &protocol::messages::StatusHeatingPayload) {
        let now = self.now();
        self.t.last_sensors_message_us = now;
        self.t.heating_received_us = now;
        self.snapshot.heating_capable = true;
        self.snapshot.heating_power_capable = payload.fine_power_capable;
        self.snapshot.heating_window_restart_capable = payload.window_restart_capable;
        self.snapshot.heater_on = payload.heater_on;
        self.snapshot.heating_power_accepted_pct = f32::from(payload.power_permille) / 10.0;
        self.snapshot.heating_lease_remaining_ms = payload.lease_remaining_ms;
    }

    fn on_log(&mut self, payload: &LogPayload) {
        if payload.code != LogCode::TwaiErrorCounters as u8 {
            return;
        }
        self.snapshot.sensors_twai_rx_errors = u16::from((payload.arg16 >> 8) as u8);
        self.snapshot.sensors_twai_tx_errors = u16::from((payload.arg16 & 0xFF) as u8);
        self.snapshot.sensors_twai_bus_errors = payload.arg32;
    }

    /// Le module capteurs a-t-il répondu à un PING par un PONG ?
    pub fn peer_roundtrip_confirmed(&self) -> bool {
        self.presence.peer_roundtrip_confirmed()
    }

    /// Présence CAN perdue (au boot, avant toute trame, elle l'est).
    pub fn presence_lost(&self) -> bool {
        self.presence.lost()
    }

    // --- Entrées : mesures locales et BLE -----------------------------------------

    /// Paire NTC de la chaudière lue sur A0/A1. Renvoie la validité.
    pub fn on_boiler_ntc_reading(
        &mut self,
        clock: Clock,
        a0_raw: i16,
        a1_raw: i16,
        read_ok: bool,
    ) -> bool {
        self.enter(clock);
        let reading = ntc::boiler_temperature(a0_raw, a1_raw, read_ok);
        self.snapshot.boiler_temperature_valid = reading.valid;
        if read_ok {
            self.snapshot.boiler_ntc_a0_raw = a0_raw;
            self.snapshot.boiler_ntc_a1_raw = a1_raw;
        }
        if reading.valid {
            self.snapshot.boiler_temperature_c = reading.temperature_c;
            self.snapshot.boiler_sensor_temperature_c =
                calibration::boiler_sensor_temperature_c(reading.temperature_c);
            self.t.boiler_received_us = self.now();
        }
        reading.valid
    }

    /// SHT40 du boîtier de l'écran : codes bruts de température et d'humidité.
    /// Une lecture en erreur invalide la mesure sans rajeunir l'ancienne.
    pub fn on_enclosure_reading(&mut self, clock: Clock, t_raw: u16, rh_raw: u16, read_ok: bool) {
        self.enter(clock);
        self.snapshot.enclosure_valid = read_ok;
        if read_ok {
            self.snapshot.enclosure_temperature_c = enclosure::temperature_c(t_raw);
            self.snapshot.enclosure_humidity_pct = enclosure::humidity_pct(rh_raw);
            self.t.enclosure_received_us = self.now();
        }
    }

    /// Code A2 de l'ADS1115 de l'écran, lu avec la paire NTC. La sonde est
    /// passée sur les capteurs : l'entrée A2 flotte, son code ne reste qu'au
    /// diagnostic et ne fait plus la pression.
    pub fn on_pressure_a2_reading(&mut self, clock: Clock, raw: i16, read_ok: bool) {
        self.enter(clock);
        self.snapshot.pressure_a2_valid = read_ok;
        if read_ok {
            self.snapshot.pressure_a2_raw = raw;
        }
    }

    /// Connexion ou perte de la balance. La définition de présence reste au
    /// cœur : connectée et une pesée reçue depuis moins de deux secondes.
    pub fn update_scale_connection(&mut self, clock: Clock, connected: bool) {
        self.enter(clock);
        self.snapshot.scale_connected = connected;
        if !connected {
            self.t.scale_received_us = 0;
        }
    }

    pub fn update_scale_weight(&mut self, clock: Clock, weight_g: f32) {
        self.enter(clock);
        // Tant que la cellule est la source, la Lunar ne compte pas.
        if self.scale_source(self.now()) == ScaleSource::Cell {
            return;
        }
        self.snapshot.weight_g = weight_g;
        self.t.scale_received_us = self.now();
        self.guided.on_weight(self.now(), weight_g);
    }

    /// Le client BLE peut-il écrire sur la balance (abonnement actif) ? Sans
    /// quoi la tare est refusée. Vrai par défaut.
    pub fn set_scale_writable(&mut self, writable: bool) {
        self.scale_writable = writable;
    }

    pub fn update_scace_connection(&mut self, clock: Clock, connected: bool) {
        self.enter(clock);
        self.snapshot.scace_connected = connected;
        if !connected {
            self.t.scace_received_us = 0;
        }
    }

    /// Échantillon de la sonde SCACE. `ok` est faux pour une trame sans
    /// température (pont hors tension, NTC ouverte ou en court-circuit).
    pub fn update_scace_temperature(&mut self, clock: Clock, centi_c: i16, ok: bool) {
        self.enter(clock);
        if ok {
            self.scace_centi_c = centi_c;
            self.snapshot.scace_temperature_c = f32::from(centi_c) / 100.0;
            self.t.scace_received_us = self.now();
        } else {
            self.t.scace_received_us = 0;
        }
    }

    pub fn set_touch_ready(&mut self, ready: bool) {
        self.snapshot.touch_ready = ready;
    }

    pub fn note_touch_press(&mut self) {
        self.snapshot.touch_press_count = self.snapshot.touch_press_count.wrapping_add(1);
        self.guided.note_press(self.now());
    }

    /// Tas interne : valeurs du moment, fournies par la plateforme.
    pub fn set_heap_stats(&mut self, free: u32, largest: u32, minimum: u32) {
        self.snapshot.internal_heap_free = free;
        self.snapshot.internal_heap_largest = largest;
        self.snapshot.internal_heap_minimum = minimum;
    }

    pub fn set_boot_time_syncing(&mut self, syncing: bool) {
        self.snapshot.boot_time_syncing = syncing;
    }

    /// Publie un événement dans le journal (réseau, heure...).
    pub fn note_event(&mut self, clock: Clock, kind: EventKind) {
        self.enter(clock);
        self.events.push(kind, self.uptime_ms());
    }

    // --- Radio et réseau ---------------------------------------------------------------

    /// État du réseau et adresse IPv4 (octet de poids faible = premier octet).
    pub fn update_network_status(&mut self, state: NetworkState, ipv4_address: u32) {
        self.snapshot.network_state = state;
        self.snapshot.ipv4_address = ipv4_address;
    }

    /// Des identifiants Wi-Fi sont-ils en NVS ? Sans eux : point d'accès de
    /// provisioning et BLE coupé. Une panne STA ne relance jamais l'AP ; seul
    /// l'oubli du réseau ([`Core::forget_network`]) repasse ici avec `false`.
    pub fn set_credentials_present(&mut self, present: bool) {
        self.credentials_present = present;
        self.refresh_radio();
    }

    /// Bascule Wi-Fi de la session (icône des réglages). Non mémorisée :
    /// chaque démarrage remet le Wi-Fi à ON. Sans effet en provisioning.
    pub fn set_wifi_enabled(&mut self, enabled: bool) {
        self.wifi_enabled = enabled;
        self.refresh_radio();
    }

    /// État radio voulu actuellement.
    pub fn radio_request(&self) -> RadioRequest {
        if !self.credentials_present {
            RadioRequest {
                wifi: WifiRequest::Provisioning,
                ble: false,
            }
        } else {
            RadioRequest {
                wifi: if self.wifi_enabled {
                    WifiRequest::Sta
                } else {
                    WifiRequest::Off
                },
                ble: true,
            }
        }
    }

    fn refresh_radio(&mut self) {
        self.snapshot.provisioning = !self.credentials_present;
        self.snapshot.ble_enabled = self.credentials_present;
        self.snapshot.wifi_enabled = self.wifi_enabled;
        let request = self.radio_request();
        if self.last_radio != Some(request) {
            self.last_radio = Some(request);
            self.out.push(Output::Radio(request));
        }
    }

    /// Oublier le réseau (réglages) : demande l'effacement des identifiants.
    /// La plateforme les efface puis appelle
    /// [`Core::set_credentials_present`]`(false)`.
    pub fn forget_network(&mut self) {
        self.out.push(Output::ForgetNetwork);
    }

    // --- Configuration ---------------------------------------------------------------

    pub fn config(&self) -> &Config {
        self.config.get()
    }

    /// Écrit une configuration validée, tout ou rien. Refusée (`Busy`) pendant
    /// une infusion, une purge ou un transfert OTA. Ramène à zéro l'état « prêt » si la consigne
    /// de température change, et coupe la chauffe si elle est désactivée.
    pub fn put_config(&mut self, clock: Clock, candidate: &Config) -> ConfigResult {
        if let Some(refused) = self.config_write_refused(clock) {
            return refused;
        }
        for _ in 0..2 {
            let previous = self.config.get().clone();
            let result = self
                .config
                .apply(&mut self.store, candidate, previous.revision);
            if result.status != ConfigStatus::StaleRevision {
                if result.status == ConfigStatus::Ok {
                    self.note_config_applied(&previous);
                }
                return result;
            }
        }
        ConfigResult::new(ConfigStatus::StaleRevision, "revision")
    }

    /// Remplace le profil d'infusion : validé, persisté avec une révision de
    /// plus, tout ou rien. Refusé (`Busy`) pendant un cycle ou un transfert
    /// OTA, comme une écriture de configuration ; `InvalidValue` (`profile`)
    /// si le profil n'est pas valide. Un profil identique à l'actuel ne
    /// touche pas à la NVS.
    pub fn put_profile(&mut self, clock: Clock, profile: &brew::Profile) -> ConfigResult {
        if let Some(refused) = self.config_write_refused(clock) {
            return refused;
        }
        let previous = self.config.get().clone();
        let result = self.config.set_profile(&mut self.store, profile);
        if result.status == ConfigStatus::Ok {
            self.note_config_applied(&previous);
        }
        result
    }

    /// Refus commun des écritures de configuration : un cycle actif ou un
    /// transfert OTA en cours.
    fn config_write_refused(&mut self, clock: Clock) -> Option<ConfigResult> {
        self.enter(clock);
        if self.snapshot_now().cycle_state.is_active() {
            return Some(ConfigResult::new(ConfigStatus::Busy, "cycle"));
        }
        // Le propriétaire flash du cœur 1 peut garder l'image staging pendant
        // tout le transfert. Attendre NVS ici bloquerait le cœur de l'UI jusqu'à
        // son watchdog, alors que l'OTA attend elle aussi ses réponses.
        if self.flash_active || self.pending_flash.is_some() {
            return Some(ConfigResult::new(ConfigStatus::Busy, "flash"));
        }
        None
    }

    /// Effets d'une configuration acceptée : la chauffe n'est plus « prête » si
    /// la consigne change, et elle est coupée si elle est désactivée.
    fn note_config_applied(&mut self, previous: &Config) {
        let applied = self.config.get();
        if !applied.heating_enabled || applied.brew_temperature_c() != previous.brew_temperature_c()
        {
            self.snapshot.brew_temperature_ready = false;
            if !applied.heating_enabled {
                self.snapshot.heating_power_pct = 0.0;
                self.snapshot.heating_requested = false;
                self.t.heating_deadline_us = 0;
                self.send_heating_power(0, false);
                self.send_heating(false, 0);
            }
        }
    }

    /// Remet les valeurs par défaut (nouvelle révision).
    pub fn reset_config(&mut self, clock: Clock) -> ConfigResult {
        self.enter(clock);
        if self.snapshot_now().cycle_state.is_active() {
            return ConfigResult::new(ConfigStatus::Busy, "cycle");
        }
        if self.flash_active || self.pending_flash.is_some() {
            return ConfigResult::new(ConfigStatus::Busy, "flash");
        }
        self.config.reset(&mut self.store)
    }

    pub fn note_http_auth_refused(&mut self) {
        self.send_log(LogCode::HttpAuthRefused, LogSeverity::Warn, 0, 0);
    }

    pub fn note_config_rejected(&mut self, field: Option<&str>) {
        self.send_log(
            LogCode::ConfigRejected,
            LogSeverity::Warn,
            config_field_arg(field),
            0,
        );
    }

    // --- Actions ----------------------------------------------------------------------

    /// Relâchement physique de l'écran tactile : n'arrête que la purge du
    /// bouton maintenu. Un rinçage du guide part d'un clic, donc d'un
    /// relâchement, et s'arrête seul au bout de sa durée.
    pub fn release_held_purge(&mut self, clock: Clock) {
        if self.guided.purging() {
            return;
        }
        self.perform_action(
            clock,
            &ActionCommand::new(Action::PurgeRelease),
            ActionSource::Ui,
        );
    }

    /// Compatibilité avec l'écran de service : purge à pression maintenue.
    pub fn set_diagnostic_purge(
        &mut self,
        clock: Clock,
        enabled: bool,
        pump_pct: u8,
    ) -> DiagnosticStatus {
        let mut command = ActionCommand::new(if enabled {
            Action::PurgePress
        } else {
            Action::PurgeRelease
        });
        command.brew.pump_pct = pump_pct;
        match self
            .perform_action(clock, &command, ActionSource::Ui)
            .status
        {
            ActionStatus::Ok => DiagnosticStatus::Ok,
            ActionStatus::BusLost => DiagnosticStatus::BusLost,
            ActionStatus::Locked => DiagnosticStatus::Locked,
            _ => DiagnosticStatus::PumpNotReady,
        }
    }

    /// Exécute une action, acceptée ou refusée avec un motif. Une infusion ne
    /// peut jamais être lancée depuis HTTP ([`ActionSource::Http`]) ; elle est
    /// permise Wi-Fi actif.
    pub fn perform_action(
        &mut self,
        clock: Clock,
        command: &ActionCommand,
        source: ActionSource,
    ) -> ActionResult {
        self.enter(clock);
        use ActionStatus as St;
        let result = |status| ActionResult::of(status);
        if command.action == Action::StartBrew && source == ActionSource::Http {
            return result(St::Unavailable);
        }
        if matches!(
            command.action,
            Action::SteamEnter | Action::SteamExit | Action::SetSteamTarget(_)
        ) {
            if source != ActionSource::Ui {
                return result(St::Unavailable);
            }
            return self.steam_action(command.action);
        }
        // En vapeur, la chaudière est trop chaude pour infuser, et la purge
        // ne reviendra qu'une fois le mode quitté.
        if self.steam.is_some()
            && matches!(
                command.action,
                Action::StartBrew | Action::PurgePress | Action::GuidedOpen
            )
        {
            return result(St::Unavailable);
        }
        if matches!(
            command.action,
            Action::SetTargetWeight(_) | Action::SetStopLead(_)
        ) {
            if source != ActionSource::Ui {
                return result(St::Unavailable);
            }
            return self.edit_profile(clock, command.action);
        }
        if matches!(
            command.action,
            Action::GuidedOpen | Action::GuidedNext | Action::GuidedQuit
        ) {
            if source == ActionSource::Http {
                return result(St::Unavailable);
            }
            return self.guided_action(clock, command.action);
        }
        if matches!(
            command.action,
            Action::ScaleCalibrateZero | Action::ScaleCalibrateMass
        ) {
            if source != ActionSource::Ui {
                return result(St::Unavailable);
            }
            return self.calibrate_scale(command.action);
        }
        if command.action == Action::Tare && self.scale_source(self.now()) == ScaleSource::Cell {
            // La tare de la cellule est locale : moyenne de 20 conversions,
            // sans BLE ni NVS.
            return result(if self.cell.begin(Job::Tare) {
                St::Ok
            } else {
                St::Unavailable
            });
        }
        if command.action == Action::Tare {
            let present = self.snapshot_now().scale_present;
            if !present || !self.scale_writable {
                return result(St::Unavailable);
            }
            self.out.push(Output::Ble(BleCommand::Tare));
            return result(St::Ok);
        }
        if command.action == Action::DismissSummary {
            if self.shot_summary_pending || self.hf.cooldown {
                return result(St::CycleActive);
            }
            let ok = self.machine.dismiss();
            if ok {
                self.snapshot.last_shot_available = false;
                self.last_shot.available = false;
            }
            self.update_cycle_snapshot();
            return result(if ok { St::Ok } else { St::NoCycle });
        }
        let snapshot = self.snapshot_now();
        let cycle_busy = snapshot.cycle_state.is_active();
        if command.action == Action::SetHeating {
            if !command.heating.on {
                self.t.heating_deadline_us = 0;
                self.snapshot.heating_requested = false;
                self.send_heating(false, 0);
                return result(St::Ok);
            }
            if command.heating.duration_ms == 0 || command.heating.duration_ms > SET_HEATING_MAX_MS
            {
                return result(St::InvalidValue);
            }
            if !self.config.get().heating_enabled {
                return result(St::Unavailable);
            }
            if self.flash_active || self.pending_flash.is_some() {
                return result(St::CycleActive);
            }
            if !snapshot.sensors_alive {
                return result(St::BusLost);
            }
            if snapshot.lockout {
                return result(St::Locked);
            }
            if !snapshot.heating_capable
                || snapshot.heating_freshness != Freshness::Fresh
                || snapshot.heater_on
                || snapshot.heating_requested
                || snapshot.heating_power_pct > 0.0
                || snapshot.heating_power_accepted_pct > 0.0
            {
                return result(St::Unavailable);
            }
            self.t.heating_deadline_us = self.now() + i64::from(command.heating.duration_ms) * 1000;
            self.snapshot.heating_requested = true;
            self.send_heating(true, command.heating.duration_ms);
            return result(St::Ok);
        }
        if command.action == Action::CloseMaintenanceValve {
            if !snapshot.sensors_alive {
                return result(St::BusLost);
            }
            self.send_maintenance_valve(false);
            return result(St::Ok);
        }
        if command.action == Action::OpenMaintenanceValve {
            if self.flash_active || self.pending_flash.is_some() {
                return result(St::CycleActive);
            }
            if !snapshot.sensors_alive {
                return result(St::BusLost);
            }
            if snapshot.lockout {
                return result(St::Locked);
            }
            if !snapshot.maintenance_valve_capable
                || snapshot.actuators_freshness != Freshness::Fresh
                || self.config.get().heating_enabled
                || snapshot.heating_requested
            {
                return result(St::Unavailable);
            }
            if cycle_busy
                || snapshot.capture_cooldown
                || snapshot.pump_pct != 0
                || (snapshot.valve_open && !snapshot.maintenance_valve_open)
            {
                return result(St::CycleActive);
            }
            self.send_maintenance_valve(true);
            return result(St::Ok);
        }
        if command.action == Action::ResetSensors {
            if !snapshot.sensors_alive {
                return result(St::BusLost);
            }
            if cycle_busy
                || snapshot.capture_cooldown
                || (self.flash_active || self.pending_flash.is_some())
            {
                return result(St::CycleActive);
            }
            self.send_set(0, 0, Origin::SetActuators);
            self.emit(Message::Reset);
            return result(St::Ok);
        }
        if command.action == Action::StopBrew {
            let stopped_during_preheat = snapshot.cycle_state == CycleState::ThermalPreheat;
            let ok = self.machine.stop(self.now_ms());
            if ok {
                self.defer_completed_shot();
            }
            self.update_cycle_snapshot();
            self.cycle_set_on = false;
            if ok {
                self.send_set(0, 0, Origin::SetActuators);
            }
            if ok && stopped_during_preheat {
                self.finish_hf_capture_without_pump();
            }
            if ok {
                self.send_log(
                    LogCode::BrewStopped,
                    LogSeverity::Info,
                    machine::StopReason::Manual as u16,
                    0,
                );
            }
            return result(if ok { St::Ok } else { St::NoCycle });
        }
        if command.action == Action::PurgeRelease {
            let ok = self.machine.purge_release(self.now_ms());
            self.update_cycle_snapshot();
            self.cycle_set_on = false;
            if ok {
                self.send_set(0, 0, Origin::SetActuators);
                self.send_log(
                    LogCode::PurgeStopped,
                    LogSeverity::Info,
                    machine::StopReason::PurgeReleased as u16,
                    0,
                );
            }
            return result(if ok { St::Ok } else { St::NoCycle });
        }
        if command.action == Action::StartBrew || command.action == Action::PurgePress {
            if self.flash_active || self.pending_flash.is_some() {
                return result(St::CycleActive);
            }
            if !snapshot.sensors_alive {
                return result(St::BusLost);
            }
            if snapshot.lockout {
                return result(St::Locked);
            }
            if snapshot.maintenance_valve_open {
                return result(St::CycleActive);
            }
            if command.action == Action::StartBrew {
                if !self.scale_present_raw(self.now()) {
                    return result(St::NoScale);
                }
                let config = self.config.get();
                if !config.heating_enabled
                    || !snapshot.brew_temperature_ready
                    || !snapshot.heating_power_capable
                    || snapshot.heating_freshness != Freshness::Fresh
                    || !snapshot.boiler_temperature_valid
                    || snapshot.boiler_temperature_freshness != Freshness::Fresh
                    || libm::fabsf(snapshot.boiler_temperature_c - config.brew_temperature_c())
                        > BREW_TEMPERATURE_TOLERANCE_C
                {
                    return result(St::Unavailable);
                }
            }
            if !snapshot.pump_ready {
                return result(St::PumpNotReady);
            }
            let wall_s = self.clock.wall_unix_s.unwrap_or(0);
            self.finalize_pending_shot();
            let machine_config = machine::Config::from(self.config.get());
            let now = self.now();
            let ok = if command.action == Action::StartBrew {
                let input = self.machine_input(now);
                self.machine.start(self.now_ms(), &machine_config, &input)
            } else {
                let duration_ms = if command.purge_duration_ms > 0 {
                    command.purge_duration_ms
                } else {
                    u32::from(machine_config.purge_max_s) * 1000
                };
                self.machine
                    .purge_press(self.now_ms(), &machine_config, duration_ms)
            };
            if ok && command.action == Action::StartBrew {
                self.shot_start_unix_s = if self.snapshot.time_known { wall_s } else { 0 };
            }
            self.update_cycle_snapshot();
            if ok && command.action == Action::StartBrew {
                self.begin_hf_capture(Origin::Brew, 0);
                self.set_telemetry_profile(TelemetryProfile::Active);
            }
            if ok {
                self.send_log(
                    if command.action == Action::StartBrew {
                        LogCode::BrewStarted
                    } else {
                        LogCode::PurgeStarted
                    },
                    LogSeverity::Info,
                    0,
                    0,
                );
            }
            return result(if ok { St::Ok } else { St::CycleActive });
        }
        if command.action != Action::SetActuators && command.action != Action::SetBrewActuators {
            return result(St::Unavailable);
        }
        if command.brew.pump_pct > 100 {
            return result(St::InvalidValue);
        }
        let snapshot = self.snapshot_now();
        if !snapshot.sensors_alive {
            return result(St::BusLost);
        }
        if snapshot.lockout {
            return result(St::Locked);
        }
        if snapshot.cycle_state.is_active()
            || (self.flash_active || self.pending_flash.is_some())
            || snapshot.maintenance_valve_open
        {
            return result(St::CycleActive);
        }
        self.send_set(
            command.brew.pump_pct,
            command.brew.ttl_ms,
            Origin::SetActuators,
        );
        result(St::Ok)
    }

    /// `SetTargetWeight` et `SetStopLead` : réécrit le profil stocké.
    fn edit_profile(&mut self, clock: Clock, action: Action) -> ActionResult {
        use ActionStatus as St;
        let profile = &self.config.get().profile;
        let edited = match action {
            Action::SetTargetWeight(grams) => config::profile_with_target_weight(profile, grams),
            Action::SetStopLead(grams) => config::profile_with_stop_lead(profile, grams),
            _ => None,
        };
        let Some(edited) = edited else {
            return ActionResult::of(St::InvalidValue);
        };
        ActionResult::of(match self.put_profile(clock, &edited).status {
            ConfigStatus::Ok => St::Ok,
            ConfigStatus::Busy => St::CycleActive,
            ConfigStatus::StorageError => St::Unavailable,
            _ => St::InvalidValue,
        })
    }

    // --- Infusion guidée ------------------------------------------------------------------

    fn steam_action(&mut self, action: Action) -> ActionResult {
        use ActionStatus as St;
        let result = |status| ActionResult::of(status);
        let expires_us = self.now() + STEAM_TIMEOUT_MS * 1000;
        match action {
            Action::SteamEnter => {
                if self.steam.is_some() {
                    return result(St::Ok);
                }
                let s = self.snapshot_now();
                let status = if self.flash_active || self.pending_flash.is_some() {
                    St::CycleActive
                } else if !s.sensors_alive {
                    St::BusLost
                } else if s.lockout {
                    St::Locked
                } else if !self.config.get().heating_enabled {
                    St::Unavailable
                } else if s.cycle_state.is_active()
                    || s.maintenance_valve_open
                    || self.guided.active()
                {
                    St::CycleActive
                } else {
                    self.steam = Some(Steam {
                        target_sensor_c: STEAM_TARGET_DEFAULT_C,
                        expires_us,
                    });
                    St::Ok
                };
                result(status)
            }
            Action::SteamExit => {
                self.steam = None;
                result(St::Ok)
            }
            Action::SetSteamTarget(target_c) => {
                let Some(steam) = self.steam.as_mut() else {
                    return result(St::Unavailable);
                };
                if !(STEAM_TARGET_MIN_C..=STEAM_TARGET_MAX_C).contains(&target_c) {
                    return result(St::InvalidValue);
                }
                steam.target_sensor_c = libm::roundf(target_c);
                steam.expires_us = expires_us;
                result(St::Ok)
            }
            _ => result(St::Unavailable),
        }
    }

    /// Quitte le mode vapeur à son échéance, ou quand la chauffe ne peut plus
    /// le tenir : chauffage désactivé, verrou, mise à jour.
    fn tick_steam(&mut self) {
        let Some(steam) = self.steam else {
            return;
        };
        if self.now() >= steam.expires_us
            || !self.config.get().heating_enabled
            || self.snapshot.lockout
            || self.flash_active
            || self.pending_flash.is_some()
        {
            self.steam = None;
        }
    }

    fn guided_action(&mut self, clock: Clock, action: Action) -> ActionResult {
        use ActionStatus as St;
        let result = |status| ActionResult::of(status);
        let now = self.now();
        let config = self.config.get();
        let s = self.snapshot_now();
        match action {
            Action::GuidedOpen => {
                if self.guided.active() {
                    return result(St::Ok);
                }
                // Les conditions d'une purge, sans celle de la chauffe : le
                // guide attend la température lui-même.
                let status = if self.flash_active || self.pending_flash.is_some() {
                    St::CycleActive
                } else if !s.sensors_alive {
                    St::BusLost
                } else if s.lockout {
                    St::Locked
                } else if s.maintenance_valve_open || s.cycle_state.is_active() {
                    St::CycleActive
                } else if !s.pump_ready {
                    St::PumpNotReady
                } else {
                    St::Ok
                };
                if status == St::Ok {
                    let wall_s = if s.time_known {
                        clock.wall_unix_s.unwrap_or(0)
                    } else {
                        0
                    };
                    self.guided.open(now, wall_s, &s, &config);
                    let profile = self.capture_profile();
                    self.set_telemetry_profile(profile);
                }
                result(status)
            }
            Action::GuidedQuit => {
                self.guided_close(clock);
                result(St::Ok)
            }
            _ => {
                if !self.guided.active() {
                    return result(St::NoCycle);
                }
                match self.guided.press(now, &s, &config) {
                    Press::Ignored => result(if self.guided.purging() {
                        St::CycleActive
                    } else {
                        St::Unavailable
                    }),
                    Press::Rinse => {
                        if !self.guided_tare(clock) {
                            return result(St::Unavailable);
                        }
                        let mut command = ActionCommand::new(Action::PurgePress);
                        command.purge_duration_ms = (RINSE_US / 1000) as u32;
                        let status = self
                            .perform_action(clock, &command, ActionSource::Ui)
                            .status;
                        if status == St::Ok {
                            let s = self.snapshot_now();
                            self.guided.purge_started(now, &s);
                        } else {
                            self.guided.refused(now, status);
                        }
                        result(status)
                    }
                    Press::Start => {
                        // L'infusion part dès que la tare est absorbée
                        // (`tick_guided`) ; un refus du cœur s'affiche alors.
                        if !self.guided_tare(clock) {
                            return result(St::Unavailable);
                        }
                        self.guided.start_requested();
                        result(St::Ok)
                    }
                }
            }
        }
    }

    /// Lance l'infusion du guide, balance tarée.
    fn guided_start(&mut self, clock: Clock) {
        let now = self.now();
        let status = self
            .perform_action(
                clock,
                &ActionCommand::new(Action::StartBrew),
                ActionSource::Ui,
            )
            .status;
        if status == ActionStatus::Ok {
            // La capture de l'infusion vient de s'ouvrir et a effacé le
            // déroulé précédent : on attache celui du guide.
            self.hf_session = Some(self.guided.started(now));
            let profile = self.capture_profile();
            self.set_telemetry_profile(profile);
        } else {
            self.guided.refused(now, status);
        }
    }

    /// Lance une étape de calibration de la cellule, refusée pendant un
    /// cycle ou si la cellule n'est pas la source.
    fn calibrate_scale(&mut self, action: Action) -> ActionResult {
        let status = if cycle_state(&self.machine).is_active() {
            self.cell.set_note(CalibrationNote::CycleActive);
            ActionStatus::CycleActive
        } else if self.scale_source(self.now()) != ScaleSource::Cell {
            self.cell.set_note(CalibrationNote::NotCell);
            ActionStatus::Unavailable
        } else {
            let step = if action == Action::ScaleCalibrateZero {
                CalibrationStep::Zero
            } else {
                CalibrationStep::Mass
            };
            if self.cell.begin(Job::Calibration(step)) {
                ActionStatus::Ok
            } else {
                self.cell.set_note(CalibrationNote::Busy);
                ActionStatus::Unavailable
            }
        };
        ActionResult::of(status)
    }

    /// Tare demandée par le guide ; un refus (balance absente ou non
    /// inscriptible) bloque le guide comme une balance perdue.
    fn guided_tare(&mut self, clock: Clock) -> bool {
        let ok = self
            .perform_action(clock, &ActionCommand::new(Action::Tare), ActionSource::Ui)
            .status
            == ActionStatus::Ok;
        if ok {
            self.guided.tare_sent(self.now());
        } else {
            self.guided.tare_refused();
        }
        ok
    }

    /// Termine le guide, après avoir relâché un rinçage en cours.
    fn guided_close(&mut self, clock: Clock) {
        if self.guided.purging() {
            self.perform_action(
                clock,
                &ActionCommand::new(Action::PurgeRelease),
                ActionSource::Ui,
            );
        }
        self.guided.close();
        let profile = self.capture_profile();
        self.set_telemetry_profile(profile);
    }

    fn tick_guided(&mut self) {
        if !self.guided.active() {
            return;
        }
        let clock = self.clock;
        let config = self.config.get();
        let s = self.snapshot_now();
        match self.guided.tick(self.now(), &s, &config) {
            Some(Request::Tare) => {
                self.guided_tare(clock);
            }
            Some(Request::Start) => self.guided_start(clock),
            Some(Request::Abandon) => self.guided_close(clock),
            None => {}
        }
    }

    // --- Mise à jour OTA ----------------------------------------------------------------

    /// Démarre une mise à jour (écran ou capteurs). Refusée pendant un cycle,
    /// une capture en récupération, ou si les actionneurs ne sont pas au
    /// repos. Pour les capteurs, le STOP part et il faut attendre l'écho :
    /// voir [`FlashStart::AwaitingStop`].
    pub fn begin_flash(&mut self, clock: Clock, target: FlashTarget, total: u32) -> FlashStart {
        self.enter(clock);
        let s = self.snapshot_now();
        if target == FlashTarget::None
            || total == 0
            || self.flash_active
            || self.pending_flash.is_some()
            || s.cycle_state.is_active()
            || s.capture_cooldown
        {
            return FlashStart::Refused;
        }
        if s.heating_requested
            || (s.actuators_freshness == Freshness::Fresh && (s.valve_open || s.pump_pct != 0))
            || (s.heating_freshness == Freshness::Fresh && s.heater_on)
        {
            return FlashStart::Refused;
        }
        if target == FlashTarget::Sensors {
            if !s.sensors_alive
                || s.actuators_freshness != Freshness::Fresh
                || (s.heating_capable && s.heating_freshness != Freshness::Fresh)
            {
                return FlashStart::Refused;
            }
            self.pending_flash = Some(PendingFlash {
                target,
                total,
                old_actuators_received_us: self.t.actuators_received_us,
                old_heating_received_us: self.t.heating_received_us,
            });
            self.emit(Message::Stop);
            return FlashStart::AwaitingStop;
        }
        // Un écran qui ne décode plus le CAN doit garder son propre chemin
        // OTA.
        self.emit(Message::Stop);
        self.activate_flash(target, total);
        FlashStart::Started
    }

    /// Les capteurs ont-ils confirmé l'arrêt (nouvel écho d'actionneurs, vanne
    /// fermée, pompe à zéro, chauffe éteinte) ? Active alors la mise à jour.
    pub fn poll_flash_stop(&mut self, clock: Clock) -> bool {
        self.enter(clock);
        let Some(pending) = self.pending_flash else {
            return false;
        };
        let echo = self.snapshot_now();
        let stopped = self.t.actuators_received_us > pending.old_actuators_received_us
            && echo.actuators_freshness == Freshness::Fresh
            && !echo.valve_open
            && echo.pump_pct == 0
            && (!echo.heating_capable
                || (self.t.heating_received_us > pending.old_heating_received_us
                    && echo.heating_freshness == Freshness::Fresh
                    && !echo.heater_on));
        if !stopped {
            return false;
        }
        self.pending_flash = None;
        self.activate_flash(pending.target, pending.total);
        true
    }

    /// Abandonne l'attente de [`Core::poll_flash_stop`] (délai dépassé).
    pub fn cancel_pending_flash(&mut self) {
        self.pending_flash = None;
    }

    fn activate_flash(&mut self, target: FlashTarget, total: u32) {
        self.flash_active = true;
        self.snapshot.flash_active = true;
        self.snapshot.flash_target = target;
        self.snapshot.flash_bytes_done = 0;
        self.snapshot.flash_bytes_total = total;
        self.profile = TelemetryProfile::Suspended;
        self.profile_dirty = true;
        self.send_set(0, 0, Origin::SetActuators);
        self.send_heating(false, 0);
    }

    pub fn update_flash_progress(&mut self, done: u32) {
        if self.snapshot.flash_active {
            self.snapshot.flash_bytes_done = done;
        }
    }

    pub fn finish_flash(&mut self) {
        self.flash_active = false;
        self.snapshot.flash_active = false;
        self.snapshot.flash_target = FlashTarget::None;
        self.profile = TelemetryProfile::Idle;
        self.profile_dirty = true;
    }

    // --- Lecture ---------------------------------------------------------------------

    /// Instantané complet, âges et fraîcheurs calculés à `clock`.
    pub fn snapshot(&mut self, clock: Clock) -> Snapshot {
        self.enter(clock);
        self.snapshot_now()
    }

    fn snapshot_now(&self) -> Snapshot {
        let now = self.now();
        let mut result = self.snapshot;
        if let Some(steam) = self.steam {
            result.steam_active = true;
            result.steam_target_c = steam.target_sensor_c;
            result.steam_remaining_s = (steam.expires_us.saturating_sub(now) / 1_000_000) as u32;
        }
        result.last_shot_available = self.last_shot.available;
        result.last_shot_weight_g = self.last_shot.weight_g;
        result.last_shot_duration_ms = self.last_shot.duration_ms;
        result.last_shot_flow_ml_s = self.last_shot.flow_ml_s;
        result.last_shot_unix_s = self.last_shot.unix_s;
        result.capture_cooldown_remaining_ms =
            if self.hf.cooldown && self.hf.cooldown_ends_at_us > now {
                ((self.hf.cooldown_ends_at_us - now) / 1000) as u32
            } else {
                0
            };
        let periods = periods_for(self.profile);
        let t = &self.t;
        result.pressure_age_ms = age_ms(t.pressure_received_us, now);
        result.boiler_temperature_age_ms = age_ms(t.boiler_received_us, now);
        result.boiler_temperature_freshness = if result.boiler_temperature_valid {
            freshness(t.boiler_received_us, BOILER_PAIR_PERIOD_MS as u16, now)
        } else {
            Freshness::Missing
        };
        if result.boiler_temperature_freshness != Freshness::Fresh {
            result.boiler_temperature_valid = false;
        }
        result.enclosure_age_ms = age_ms(t.enclosure_received_us, now);
        result.enclosure_freshness = if result.enclosure_valid {
            freshness(t.enclosure_received_us, 1000, now)
        } else {
            Freshness::Missing
        };
        if result.enclosure_freshness != Freshness::Fresh {
            result.enclosure_valid = false;
        }
        result.sensors_enclosure_age_ms = age_ms(t.sensors_enclosure_received_us, now);
        result.sensors_enclosure_freshness = if result.sensors_enclosure_valid {
            freshness(
                t.sensors_enclosure_received_us,
                ENCLOSURE_STATUS_PERIOD_MS,
                now,
            )
        } else {
            Freshness::Missing
        };
        if result.sensors_enclosure_freshness != Freshness::Fresh {
            result.sensors_enclosure_valid = false;
        }
        result.flow_age_ms = age_ms(t.flow_received_us, now);
        result.pump_age_ms = age_ms(t.pump_received_us, now);
        result.actuators_age_ms = age_ms(t.actuators_received_us, now);
        result.heating_age_ms = age_ms(t.heating_received_us, now);
        result.heating_freshness = freshness(t.heating_received_us, HEATING_STATUS_PERIOD_MS, now);
        if result.heating_freshness != Freshness::Fresh {
            result.heater_on = false;
            result.heating_lease_remaining_ms = 0;
        }
        result.pressure_freshness = if result.pressure_valid {
            freshness(t.pressure_received_us, PRESSURE_STATUS_PERIOD_MS, now)
        } else {
            Freshness::Missing
        };
        result.flow_freshness = if result.flow_valid {
            freshness(t.flow_received_us, periods.flow, now)
        } else {
            Freshness::Missing
        };
        result.pump_freshness = if t.pump_received_us == 0 {
            Freshness::Missing
        } else {
            freshness(t.pump_received_us, periods.pump, now)
        };
        if result.pump_freshness != Freshness::Fresh {
            // Une vitesse périmée ne doit pas passer pour la vitesse courante.
            result.pump_rpm = 0;
            result.pump_displaced_ml_s = 0.0;
        }
        result.actuators_freshness = freshness(t.actuators_received_us, periods.actuators, now);
        result.sensors_alive =
            t.last_sensors_message_us != 0 && now - t.last_sensors_message_us <= 3 * 1000 * 1000;
        result.flow_last_edge_age_ms = age_ms(t.last_flow_edge_received_us, now);
        result.scale_source = self.scale_source(now);
        result.scale_present = result.scale_source != ScaleSource::None;
        result.scale_age_ms = age_ms(
            if result.scale_source == ScaleSource::Cell {
                t.cell_received_us
            } else {
                t.scale_received_us
            },
            now,
        );
        result.scale_raw = self.cell.raw();
        result.scale_zero_raw = self.cell.zero_current();
        result.scale_counts_per_g = self.cell.counts_per_g();
        result.scale_calibration = self.cell.view();
        result.scace_age_ms = age_ms(t.scace_received_us, now);
        result.scace_valid = scace::is_valid(result.scace_connected, t.scace_received_us, now);
        if t.last_flow_edge_received_us == 0
            || now - t.last_flow_edge_received_us > FLOW_SILENCE_MS * 1000
        {
            result.flow_ml_s = 0.0;
        }
        // Les capteurs ne donnent leur uptime qu'au PING de démarrage et aux
        // vérifications de présence, rares en service : sans extrapolation,
        // il resterait figé à sa valeur du démarrage. Le C++ le laissait figé.
        if result.sensors_alive && t.sensors_identity_received_us != 0 {
            let elapsed_s = ((now - t.sensors_identity_received_us) / 1_000_000) as u32;
            result.sensors_uptime_s = result.sensors_uptime_s.saturating_add(elapsed_s);
        }
        result.screen_uptime_s = (now / 1_000_000) as u32;
        result.guided = self.guided.view(now, &result, &self.config.get());
        result
    }

    /// Déroulé du guide attaché à la capture HF courante, s'il y en a un.
    pub fn hf_capture_session(&self) -> Option<&Session> {
        self.hf_session.as_ref()
    }

    /// Versions, boîtier et profil à écrire dans l'en-tête de la capture HF :
    /// les versions sont celles de la télémétrie, le boîtier et le profil ceux
    /// copiés au départ.
    pub fn hf_capture_context(&self) -> hf_capture::Context {
        let s = &self.snapshot;
        let sensors = (
            s.sensors_version_major,
            s.sensors_version_minor,
            s.sensors_version_patch,
        );
        hf_capture::Context {
            screen_version: (
                s.screen_version_major,
                s.screen_version_minor,
                s.screen_version_patch,
            ),
            sensors_version: (sensors != (0, 0, 0)).then_some(sensors),
            enclosure: self.hf.enclosure,
            profile: self.hf.profile.clone(),
        }
    }

    /// Instantané de la capture HF.
    pub fn hf_capture_info(&self) -> hf_capture::Info {
        self.hf.info()
    }

    /// Échantillon `index`, disponible seulement une fois la capture complète.
    pub fn hf_capture_sample(&self, index: u16) -> Option<hf_capture::Sample> {
        if self.hf.complete {
            self.hf.samples.get(usize::from(index)).copied()
        } else {
            None
        }
    }

    /// Les échantillons de la capture complète (vide si elle est active ou
    /// absente).
    pub fn hf_capture_samples(&self) -> &[hf_capture::Sample] {
        if self.hf.complete {
            &self.hf.samples
        } else {
            &[]
        }
    }

    /// Entrée générique pour une boucle d'événements. Le temps passe par
    /// `clock`.
    pub fn handle(&mut self, clock: Clock, input: Input) -> Reply {
        match input {
            Input::Tick => self.tick(clock),
            Input::CanFrame(frame) => self.on_can_frame(clock, &frame),
            Input::ScaleConnection(c) => self.update_scale_connection(clock, c),
            Input::ScaleWeight(w) => self.update_scale_weight(clock, w),
            Input::ScaceConnection(c) => self.update_scace_connection(clock, c),
            Input::ScaceSample(s) => self.update_scace_temperature(clock, s.centi_c, s.ok),
            Input::BoilerNtc {
                a0_raw,
                a1_raw,
                read_ok,
            } => {
                self.on_boiler_ntc_reading(clock, a0_raw, a1_raw, read_ok);
            }
            Input::PressureA2 { raw, read_ok } => self.on_pressure_a2_reading(clock, raw, read_ok),
            Input::TouchReady(r) => self.set_touch_ready(r),
            Input::TouchPress => self.note_touch_press(),
            Input::Network {
                state,
                ipv4_address,
            } => self.update_network_status(state, ipv4_address),
            Input::BootTimeSyncing(s) => self.set_boot_time_syncing(s),
            Input::CredentialsPresent(p) => self.set_credentials_present(p),
            Input::WifiEnabled(e) => self.set_wifi_enabled(e),
            Input::HeapStats {
                free,
                largest,
                minimum,
            } => self.set_heap_stats(free, largest, minimum),
            Input::Action { command, source } => {
                return Reply::Action(self.perform_action(clock, &command, source));
            }
            Input::PutConfig(config) => return Reply::Config(self.put_config(clock, &config)),
            Input::ResetConfig => return Reply::Config(self.reset_config(clock)),
            Input::ForgetNetwork => self.forget_network(),
            Input::Event(kind) => self.note_event(clock, kind),
        }
        Reply::None
    }
}

fn now_ms_of(now_us: i64) -> u64 {
    (now_us / 1000) as u64
}
