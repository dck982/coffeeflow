//! Machine d'état du module capteurs : actionneurs, bail, présence, verrou
//! de 60 s, chauffe, pompe, publications périodiques, réception FLASH et
//! validation de l'image.
//!
//! Tout le matériel passe par [`Hw`] : le firmware l'implémente avec les
//! broches, l'I2C, le TWAI et la flash ; les tests, avec un faux. La logique
//! tourne dans une seule tâche, donc sans verrou : le C++ en avait besoin
//! pour sa chauffe (réception CAN et tâche de sécurité), ici une trame et un
//! tick ne s'exécutent jamais en même temps.

use protocol::messages::{
    FlashCtrlPayload, LogPayload, MaintenanceValvePayload, NodeIdentityPayload, ReqStatusPayload,
    SetHeatingPayload, SetHeatingPowerPayload, SetPayload, StatusActuatorsPayload,
    StatusEnclosurePayload, StatusFlowPayload, StatusHeatingPayload, StatusPressurePayload,
    StatusPumpPayload, StatusScalePayload,
};
use protocol::version::HEATING_PROTOCOL_CONFIRMATION_TOKEN;
use protocol::{Dest, FIRMWARE_VERSION, Frame, LogCode, LogSeverity, Message, MessageType, Node};

use crate::flash_rx::{
    BeginOutcome, BlockStartOutcome, DataOutcome, EndOutcome, FlashReceiver, FlashSink,
};
use crate::flow::FlowCounter;
use crate::heating_pwm::HeatingPwm;
use crate::pump::{TachCounter, pump_duty, pump_target_rpm};

/// Pression de l'écran (`calibration.rs`, A2) : bar = (code − 3167,3) ×
/// 0,00075.
const PRESSURE_ZERO_CODE: f32 = 3167.3;
const PRESSURE_BAR_PER_CODE: f32 = 0.00075;

/// Pression au refoulement pour la consigne de la pompe : 0 si absente ou
/// invraisemblable, la consigne restant celle d'une pompe sans charge.
pub fn pump_load_bar(code: Option<i16>) -> f32 {
    match code {
        Some(code) if PRESSURE_PLAUSIBLE_CODES.contains(&code) => {
            (f32::from(code) - PRESSURE_ZERO_CODE) * PRESSURE_BAR_PER_CODE
        }
        _ => 0.0,
    }
}
use crate::scale::Scale;

pub use crate::pump::{PUMP_DUTY_BITS, PUMP_DUTY_FULL};

/// Plancher des publications `STATUS_PUMP`.
pub const PUMP_PERIOD_FLOOR_MS: u16 = 50;
/// Vitesse visée au-dessus de laquelle la pompe doit tourner : 300 tr/min,
/// soit ≈ 0,32 V à vide, au-dessus du plancher de démarrage (0,18 V).
pub const PUMP_FAULT_MIN_RPM: u16 = 300;
/// Défaut du tachymètre : consigne au-dessus de 0,3 V depuis plus de ce
/// délai...
pub const PUMP_FAULT_DRIVE_US: i64 = 500 * 1000;
/// ... et aucun front accepté depuis ce délai.
pub const PUMP_FAULT_NO_EDGE_US: i64 = 300 * 1000;
/// La pompe se réarme après 10 ms à 0 V : un redémarrage attend au moins
/// ce délai après la coupure sur défaut.
pub const PUMP_REARM_US: i64 = 50 * 1000;
/// Un SET à 0 laisse la vanne ouverte jusqu'à l'arrêt de la pompe, lu sur
/// le tachymètre, et au plus ce délai : une pompe volumétrique qui ralentit
/// contre une vanne fermée monte en pression. Sans charge, elle met
/// ≈ 0,7 s à s'arrêter, arrêt détecté compris.
pub const VALVE_CLOSE_MAX_DELAY_US: i64 = 1000 * 1000;
/// Fin d'infusion : sous au moins 5 bar, pompe à 2 000 tr/min au plus, la
/// vanne se ferme quand le groupe passe sous `VALVE_CLOSE_BREW_END_CODE`,
/// au plus tard après `VALVE_CLOSE_MAX_DELAY_US`. Tenue jusqu'à l'arrêt de
/// la pompe (≈ 0,9 s), elle laissait la galette vider le groupe jusqu'à
/// 6,5 bar et de l'eau sur la galette ; fermée avec la pompe, vers 9 bar, la
/// décharge par la purge aspirait la galette contre la douchette. À
/// 9 bar, la fuite interne de la MPB015 (≈ 5,3 ml/s, 880 tr/min) absorbe
/// presque tout ce qu'elle refoule en ralentissant : la chaudière fermée ne
/// monte pas. 2 000 tr/min laissent passer l'espresso (≈ 1 250 tr/min) et
/// un débit de ≈ 6 ml/s à 9 bar.
/// Plus vite ou sous 5 bar (purge, rinçage), la règle du tachymètre reste.
/// 5 bar = 3167,3 + 5 / 0,00075 codes.
pub const VALVE_CLOSE_BREW_END_MIN_PRESSURE_CODE: i16 = 9834;
pub const VALVE_CLOSE_BREW_END_MAX_RPM: u16 = 2000;
/// 7,5 bar = 3167,3 + 7,5 / 0,00075 = 13 167,3 codes, arrondi vers le bas :
/// la vanne se ferme strictement sous 7,5 bar. Après l'arrêt de la pompe, le
/// groupe met ≈ 0,4 s à y descendre ; lue toutes les 100 ms, la fermeture
/// tombe vers 7,0 à 7,5 bar.
pub const VALVE_CLOSE_BREW_END_CODE: i16 = 13167;
/// Marche à sec : vitesse mesurée au-dessus de ce seuil... À 500 tr/min,
/// la MPB015 déplace 3 ml/s ; sous 1 bar, sa fuite en reprend moins de
/// 1 ml/s, et le Digmesa compte au moins 5 impulsions par seconde.
pub const DRY_MIN_RPM: u16 = 500;
/// ... sans front Digmesa et avec une pression sous 1 bar, tout cela tenu
/// pendant ce délai.
pub const DRY_HOLD_US: i64 = 2000 * 1000;
/// Pression de l'écran (`calibration.rs`, A2) : bar = (code − 3167,3) ×
/// 0,00075, donc 1 bar = 3167,3 + 1 / 0,00075 = 4500,6 codes. 4 500 arrondit
/// vers le bas : une pression d'exactement 1 bar n'est pas « sous 1 bar ».
pub const DRY_PRESSURE_MAX_CODE: i16 = 4500;
/// Une pression plus vieille que cela se relit avant de juger la marche à
/// sec ou la fermeture de la vanne en fin d'infusion.
pub const DRY_PRESSURE_MAX_AGE_US: i64 = 300 * 1000;
/// Règle de marche à sec active. À couper pour faire tourner la pompe au
/// banc sans Digmesa en amont : sans impulsion, la règle l'arrêterait en 2 s.
pub const DRY_RULE_ENABLED: bool = true;
/// Plancher des publications `STATUS_PRESSURE`, pour qu'une requête mal
/// formée ne sature pas le bus.
pub const PRESSURE_PERIOD_FLOOR_MS: u16 = 100;
/// Plancher des publications `STATUS_ENCLOSURE` : le TMP102 convertit toutes
/// les 250 ms.
pub const ENCLOSURE_PERIOD_FLOOR_MS: u16 = 250;
/// Plancher des publications `STATUS_SCALE` : le NAU7802 convertit à 40 SPS,
/// une conversion toutes les 25 ms.
pub const SCALE_PERIOD_FLOOR_MS: u16 = 25;
/// Demi-intervalle de conversion à 40 SPS.
pub const SCALE_PERIOD_TOLERANCE_US: i64 = 12_500;
/// Sans conversion (NAU7802 absent ou en mise en route), une trame
/// `flags = 0` par seconde tant que la publication est demandée.
pub const SCALE_ABSENT_PERIOD_US: i64 = 1000 * 1000;
/// Codes ADS1115 (±4,096 V, 125 µV par code) acceptés comme sortie d'une
/// sonde XDB401 branchée sur J10, soit 0,279–2,60 V. En bas, −0,70 bar : au
/// repos, la chaudière purgée chaude puis refroidie tire le circuit fermé
/// jusqu'à −0,47 bar environ. Hors de cette fenêtre, la sonde est tenue pour
/// absente.
pub const PRESSURE_PLAUSIBLE_CODES: core::ops::RangeInclusive<i16> = 2230..=20800;

pub const LEASE_DEFAULT_US: i64 = 500 * 1000;
pub const PRESENCE_SILENCE_BEFORE_CHECK_US: i64 = 1500 * 1000;
pub const PRESENCE_PING_INTERVAL_US: i64 = 500 * 1000;
pub const PRESENCE_CHECK_BAIL_US: i64 = 1500 * 1000;
pub const RUNTIME_LOCKOUT_US: i64 = 60 * 1000 * 1000;
pub const RUNTIME_REARM_GAP_US: i64 = 2000 * 1000;
pub const TWAI_COUNTERS_LOG_PERIOD_US: i64 = 5000 * 1000;
pub const TICK_PERIOD_US: i64 = 100 * 1000;
pub const HEATING_MAX_DURATION_MS: u16 = 30000;
pub const HEATING_POWER_LEASE_MS: u16 = 1500;
/// Image non confirmée par l'écran : retour en arrière au bout de ce délai.
pub const OTA_VALIDATION_TIMEOUT_US: i64 = 30 * 1000 * 1000;

/// Motifs de fermeture de la vanne de maintenance, `arg16` du LOG.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum MaintenanceValveClose {
    Command = 0,
    Duration = 1,
    BrewSet = 2,
    Safety = 3,
}

/// Compteurs d'erreur du contrôleur CAN, seul diagnostic de câblage sans
/// oscilloscope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TwaiCounters {
    pub rx_errors: u8,
    pub tx_errors: u8,
    pub bus_errors: u32,
}

/// Le matériel vu par la logique.
pub trait Hw: FlashSink {
    /// Microsecondes depuis le démarrage.
    fn now_us(&self) -> i64;
    /// Vanne : sortie haute = ouverte.
    fn set_valve(&mut self, open: bool);
    /// Chauffe : `true` = SSR actif.
    fn set_heater(&mut self, on: bool);
    /// Rapport cyclique de la consigne de la pompe, en unités du LEDC 14
    /// bits : 0 = toujours bas (0 V), [`PUMP_DUTY_FULL`] = toujours haut.
    fn set_pump_duty(&mut self, duty: u16);
    /// Vitesse visée par la consigne posée, 0 à l'arrêt : référence du
    /// filtre des fronts parasites du tachymètre.
    fn set_tach_target_rpm(&mut self, rpm: u16);
    /// Met la trame en file d'émission. Une file pleine la perd.
    fn send(&mut self, frame: Frame);
    fn flow(&self) -> FlowCounter;
    /// Tachymètre de la pompe, alimenté par l'interruption GPIO.
    fn pump_tach(&self) -> TachCounter;
    fn twai_counters(&mut self) -> Option<TwaiCounters>;
    /// Température du TMP102 de la carte, en 1/16 °C. `None` s'il ne répond
    /// pas.
    fn enclosure_temperature_raw(&mut self) -> Option<i16>;
    /// Dernier code de l'ADS1115 sur la sonde de pression (AIN1). `None`
    /// si la transaction échoue.
    fn pressure_raw(&mut self) -> Option<i16>;
    /// Lit `buf.len()` octets du NAU7802 (0x2A) à partir du registre `reg`,
    /// en une transaction. `false` si le NAU7802 ne répond pas.
    fn scale_read(&mut self, reg: u8, buf: &mut [u8]) -> bool;
    /// Écrit un registre du NAU7802. `false` si le NAU7802 ne répond pas.
    fn scale_write(&mut self, reg: u8, value: u8) -> bool;
    /// Écrit le verrou 60 s en mémoire RTC persistante.
    fn store_lockout(&mut self, active: bool);
    /// `esp_ota_mark_app_valid_cancel_rollback` : l'image courante passe
    /// `VALID`.
    fn ota_mark_valid(&mut self) -> bool;
}

/// Ce que la boucle du firmware doit faire après un message ou un tick : le
/// temps de laisser partir le LOG (50 ms), puis redémarrer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    Reboot,
    /// Invalide l'image courante puis redémarre : le bootloader revient sur
    /// l'image précédente.
    RollbackReboot,
}

#[derive(Debug, Clone, Copy)]
pub struct Config {
    /// Verrou 60 s relu de la mémoire RTC (déjà remis à zéro au power-on).
    pub lockout_active: bool,
    /// `Some(état otadata brut)` si l'image tourne en `NEW` ou
    /// `PENDING_VERIFY`.
    pub ota_pending: Option<u32>,
    /// `false` (feature `no-validate`) : la confirmation de l'écran est
    /// ignorée et la carte redémarre au bout de 30 s.
    pub validate: bool,
}

pub struct Machine<H: Hw> {
    pub hw: H,
    validate: bool,

    lockout_active: bool,

    valve_open: bool,
    /// Fin au plus tard de la vanne tenue ouverte après un SET à 0, 0 =
    /// aucune.
    valve_hold_deadline_us: i64,
    /// Fin d'infusion : la vanne tenue attend la pression du groupe, pas
    /// l'arrêt de la pompe.
    valve_hold_on_pressure: bool,
    maintenance_valve: bool,
    heater_on: bool,
    heating_deadline_us: i64,
    heating_power_mode: bool,
    heating_power_permille: u16,
    pwm: HeatingPwm,
    pump_pct: u8,
    /// Dernier rapport cyclique posé sur la pompe.
    pump_duty: u16,
    /// Un cycle de pompe est en cours (consigne commandée au-dessus de 0).
    pump_cycle_active: bool,
    /// Défaut de tachymètre verrouillé jusqu'au prochain SET parti de 0.
    pump_fault: bool,
    /// Marche à sec verrouillée, comme `pump_fault`.
    pump_dry: bool,
    /// Instant de la dernière coupure sur défaut.
    pump_fault_cut_us: i64,
    /// Début de la consigne au-dessus de 0,3 V appliquée, 0 = aucune.
    pump_drive_since_us: i64,
    /// Règle de marche à sec active, `DRY_RULE_ENABLED` au démarrage.
    pub(crate) dry_rule_enabled: bool,
    /// Début de la fenêtre de marche à sec, 0 = conditions non réunies.
    dry_since_us: i64,
    /// Dernier front Digmesa vu par la règle, pour détecter une impulsion.
    dry_flow_edge_us: i64,
    /// Dernière pression lue par `send_status_pressure` et son instant.
    pressure_cache: Option<(Option<i16>, i64)>,
    legacy_command_logged: bool,
    /// 0 = pas de bail actif.
    lease_deadline_us: i64,

    /// 0 = pas de marche en cours.
    run_start_us: i64,
    /// 0 = pas actuellement à l'arrêt.
    off_since_us: i64,

    last_presence_rx_us: i64,
    presence_check_started_us: i64,
    last_own_ping_us: i64,
    presence_probe_count: u8,
    /// État de repos correct : carte seule sur la table.
    presence_lost: bool,

    ota_pending_verify: bool,
    ota_boot_state: u32,
    ota_pending_since_us: i64,
    ota_roundtrip_confirmed: bool,
    ota_screen_confirmed: bool,

    pressure_period_ms: u16,
    pressure_last_sent_us: i64,
    /// Dernier état publié de la sonde, pour ne journaliser que les
    /// changements.
    pressure_present: bool,
    flow_period_ms: u16,
    flow_last_sent_us: i64,
    pump_period_ms: u16,
    pump_last_sent_us: i64,
    actuators_period_ms: u16,
    actuators_last_sent_us: i64,
    heating_period_ms: u16,
    heating_last_sent_us: i64,
    enclosure_period_ms: u16,
    enclosure_last_sent_us: i64,
    pub(crate) scale: Scale,
    scale_period_ms: u16,
    scale_last_sent_us: i64,

    twai_last_log_us: i64,

    flash: FlashReceiver,
    action: Action,
}

impl<H: Hw> Machine<H> {
    pub fn new(hw: H, cfg: Config) -> Self {
        let now = hw.now_us();
        Self {
            hw,
            validate: cfg.validate,
            lockout_active: cfg.lockout_active,
            valve_open: false,
            valve_hold_deadline_us: 0,
            valve_hold_on_pressure: false,
            maintenance_valve: false,
            heater_on: false,
            heating_deadline_us: 0,
            heating_power_mode: false,
            heating_power_permille: 0,
            pwm: HeatingPwm::new(),
            pump_pct: 0,
            pump_duty: 0,
            pump_cycle_active: false,
            pump_fault: false,
            pump_dry: false,
            pump_fault_cut_us: i64::MIN / 2,
            pump_drive_since_us: 0,
            dry_rule_enabled: DRY_RULE_ENABLED,
            dry_since_us: 0,
            dry_flow_edge_us: 0,
            pressure_cache: None,
            legacy_command_logged: false,
            lease_deadline_us: 0,
            run_start_us: 0,
            off_since_us: 0,
            // En attente, pas encore vu de pair.
            last_presence_rx_us: now - PRESENCE_SILENCE_BEFORE_CHECK_US,
            presence_check_started_us: 0,
            last_own_ping_us: 0,
            presence_probe_count: 0,
            presence_lost: true,
            ota_pending_verify: cfg.ota_pending.is_some(),
            ota_boot_state: cfg.ota_pending.unwrap_or(0),
            ota_pending_since_us: now,
            ota_roundtrip_confirmed: false,
            ota_screen_confirmed: false,
            pressure_period_ms: 0,
            pressure_last_sent_us: 0,
            pressure_present: false,
            flow_period_ms: 0,
            flow_last_sent_us: 0,
            pump_period_ms: 0,
            pump_last_sent_us: 0,
            actuators_period_ms: 0,
            actuators_last_sent_us: 0,
            heating_period_ms: 0,
            heating_last_sent_us: 0,
            enclosure_period_ms: 0,
            enclosure_last_sent_us: 0,
            scale: Scale::new(),
            scale_period_ms: 0,
            scale_last_sent_us: 0,
            twai_last_log_us: 0,
            flash: FlashReceiver::new(),
            action: Action::None,
        }
    }

    /// Identité au démarrage : le PING versionné informe aussitôt l'écran, et
    /// le PONG reçu participe à la validation d'une image OTA.
    pub fn start(&mut self) {
        self.send_ping(Dest::Screen);
        self.send_log(LogCode::Boot, LogSeverity::Info, 0, 0);
        if self.ota_pending_verify {
            self.send_log(
                LogCode::OtaPendingVerify,
                LogSeverity::Info,
                0,
                self.ota_boot_state,
            );
        }
    }

    /// Dernier message du démarrage, une fois I2C et débitmètre en place.
    pub fn ready(&mut self) {
        self.send_log(LogCode::Ready, LogSeverity::Info, 0, 0);
    }

    /// Redémarrage demandé, à exécuter par le firmware après 50 ms.
    pub fn take_action(&mut self) -> Action {
        core::mem::replace(&mut self.action, Action::None)
    }

    pub fn lockout_active(&self) -> bool {
        self.lockout_active
    }

    // ---------------------------------------------------------------- envoi

    fn send_message(&mut self, message: Message, dest: Dest) {
        let frame = message.encode_routed(Node::Sensors, dest);
        self.hw.send(frame);
    }

    fn uptime_s(&self) -> u32 {
        (self.hw.now_us() / 1_000_000) as u32
    }

    fn send_log(&mut self, code: LogCode, severity: LogSeverity, arg16: u16, arg32: u32) {
        let payload = LogPayload {
            code: code as u8,
            severity: severity as u8,
            arg16,
            arg32,
        };
        self.send_message(Message::Log(payload), Dest::Broadcast);
    }

    fn send_pong(&mut self) {
        let identity = NodeIdentityPayload::new(Node::Sensors, FIRMWARE_VERSION, self.uptime_s());
        self.send_message(Message::Pong(identity), Dest::Screen);
    }

    fn send_ping(&mut self, dest: Dest) {
        let identity = NodeIdentityPayload::new(Node::Sensors, FIRMWARE_VERSION, self.uptime_s());
        self.send_message(Message::Ping(identity), dest);
    }

    fn send_status_actuators(&mut self) {
        let t = self.hw.now_us();
        let lease_remaining = if self.lease_deadline_us > t {
            (self.lease_deadline_us - t) / 1000
        } else {
            0
        };
        let continuous_ms = if self.run_start_us != 0 {
            (t - self.run_start_us) / 1000
        } else {
            0
        };
        let mut flags = StatusActuatorsPayload::FLAG_MAINTENANCE_VALVE_CAPABLE;
        if self.lockout_active {
            flags |= StatusActuatorsPayload::FLAG_LOCKOUT;
        }
        // Prête sauf pendant le cycle fautif : le bit retombe quand l'écran
        // cesse de commander la pompe, pour qu'il puisse repartir.
        if !(self.pump_latched() && self.commanded_pct() > 0) {
            flags |= StatusActuatorsPayload::FLAG_PUMP_READY;
        }
        // Toujours 1 : une sortie PWM locale ne détecte pas la pompe.
        flags |= StatusActuatorsPayload::FLAG_PUMP_PRESENT;
        if self.pump_latched() {
            flags |= StatusActuatorsPayload::FLAG_PUMP_FAULT;
        }
        if self.maintenance_valve {
            flags |= StatusActuatorsPayload::FLAG_MAINTENANCE_VALVE_OPEN;
        }
        let payload = StatusActuatorsPayload {
            valve_open: self.valve_output(),
            pump_pct: self.pump_pct,
            lease_remaining_ms: lease_remaining.min(0xFFFF) as u16,
            continuous_on_ms: continuous_ms.min(0xFFFF) as u16,
            flags,
        };
        self.send_message(Message::StatusActuators(payload), Dest::Screen);
    }

    fn send_status_heating(&mut self) {
        let now = self.hw.now_us();
        let remaining = if self.heating_deadline_us > now {
            (self.heating_deadline_us - now) / 1000
        } else {
            0
        };
        let payload = StatusHeatingPayload {
            heater_on: self.heater_on,
            lease_remaining_ms: remaining as u16,
            power_capable: true,
            fine_power_capable: true,
            window_restart_capable: true,
            power_permille: if self.heating_power_mode {
                self.heating_power_permille
            } else {
                0
            },
        };
        self.send_message(Message::StatusHeating(payload), Dest::Screen);
    }

    /// Sonde analogique sur J10, lue juste avant l'envoi. Le code brut part
    /// tel quel dans `pressure_raw` : l'écran lui applique la calibration de
    /// son A2, même ADS1115, même pleine échelle. Bit 0 seulement si le code
    /// est plausible ; sinon la valeur reste invalide (drapeaux à 0).
    fn send_status_pressure(&mut self) {
        let raw = self.hw.pressure_raw();
        self.pressure_cache = Some((raw, self.hw.now_us()));
        let present = raw.is_some_and(|code| PRESSURE_PLAUSIBLE_CODES.contains(&code));
        if present != self.pressure_present {
            self.pressure_present = present;
            log::info!(
                "sonde de pression {}, code {raw:?}",
                if present { "présente" } else { "absente" }
            );
        }
        let payload = StatusPressurePayload {
            pressure_raw: match raw {
                Some(code) if present => code as u32,
                _ => 0,
            },
            timestamp_ms: ((self.hw.now_us() / 1000) & 0xFFFF) as u16,
            flags: u8::from(present),
            ..StatusPressurePayload::default()
        };
        self.send_message(Message::StatusPressure(payload), Dest::Screen);
    }

    fn send_status_enclosure(&mut self) {
        let raw = self.hw.enclosure_temperature_raw();
        let payload = StatusEnclosurePayload {
            temperature_raw: raw.unwrap_or(0),
            timestamp_ms: ((self.hw.now_us() / 1000) & 0xFFFF) as u16,
            flags: if raw.is_some() {
                StatusEnclosurePayload::FLAG_VALID
            } else {
                0
            },
        };
        self.send_message(Message::StatusEnclosure(payload), Dest::Screen);
    }

    fn send_status_flow(&mut self) {
        let flow = self.hw.flow();
        let payload = StatusFlowPayload {
            pulse_count: flow.pulse_count,
            last_edge_ms: ((flow.last_edge_us / 1000) & 0xFFFF) as u16,
            // Bit 0 toujours à 1 : une entrée GPIO ne permet pas de détecter
            // l'absence du débitmètre.
            flags: 0x01,
        };
        self.send_message(Message::StatusFlow(payload), Dest::Screen);
    }

    fn send_status_pump(&mut self) {
        let tach = self.hw.pump_tach();
        let mut flags = 0;
        if tach.seen() {
            flags |= StatusPumpPayload::FLAG_TACH_SEEN;
        }
        if self.pump_fault {
            flags |= StatusPumpPayload::FLAG_FAULT;
        }
        if self.pump_dry {
            flags |= StatusPumpPayload::FLAG_DRY;
        }
        let payload = StatusPumpPayload {
            tach_pulses: tach.pulse_count,
            rpm: tach.rpm(self.hw.now_us()),
            flags,
        };
        self.send_message(Message::StatusPump(payload), Dest::Screen);
    }

    fn send_flash_ack(&mut self, ctrl: FlashCtrlPayload) {
        self.send_message(Message::FlashCtrl(ctrl), Dest::Screen);
    }

    // -------------------------------------------------------------- sorties

    fn apply_valve(&mut self) {
        let open = self.valve_output();
        self.hw.set_valve(open);
    }

    /// État réel de la vanne : celle que l'écran commande, sauf pendant un
    /// cycle dont la pompe est en défaut. La pompe ne repartira pas avant le
    /// prochain cycle, donc la vanne se ferme avec elle. La vidange (pompe à
    /// 0) n'est pas concernée. Après un SET à 0, elle reste ouverte tant que
    /// la pompe tourne encore.
    fn valve_output(&self) -> bool {
        (self.valve_open && !(self.pump_latched() && self.commanded_pct() > 0))
            || self.valve_hold_deadline_us != 0
    }

    fn force_heating_off(&mut self) {
        self.heater_on = false;
        self.heating_deadline_us = 0;
        self.heating_power_mode = false;
        self.heating_power_permille = 0;
        self.pwm.reset();
        self.hw.set_heater(false);
    }

    fn end_maintenance_valve(&mut self, reason: MaintenanceValveClose) {
        if !self.maintenance_valve {
            return;
        }
        self.maintenance_valve = false;
        self.send_log(
            LogCode::MaintenanceValveClosed,
            LogSeverity::Info,
            reason as u16,
            0,
        );
    }

    /// Coupe les actionneurs immédiatement, sans toucher au verrou lui-même.
    fn force_actuators_off(&mut self) {
        self.end_maintenance_valve(MaintenanceValveClose::Safety);
        self.valve_open = false;
        self.valve_hold_deadline_us = 0;
        self.pump_pct = 0;
        self.lease_deadline_us = 0;
        self.apply_valve();
        self.apply_pump();
    }

    // ------------------------------------------------------------- pompe

    /// Consigne commandée : celle du dernier SET tant que la vanne est
    /// ouverte, sinon 0 (la vanne de maintenance tient `pump_pct` à 0).
    fn commanded_pct(&self) -> u8 {
        if self.valve_open { self.pump_pct } else { 0 }
    }

    fn pump_latched(&self) -> bool {
        self.pump_fault || self.pump_dry
    }

    fn set_pump_duty(&mut self, duty: u16) {
        self.pump_duty = duty;
        self.hw.set_pump_duty(duty);
        let rpm = if duty == 0 {
            0
        } else {
            pump_target_rpm(self.commanded_pct())
        };
        self.hw.set_tach_target_rpm(rpm);
    }

    /// Seul chemin qui pose le rapport cyclique, donc celui de toutes les
    /// coupures : consigne commandée à 0, défaut verrouillé, ou redémarrage
    /// trop proche d'une coupure sur défaut, rapport cyclique à 0.
    ///
    /// Un cycle qui part de 0 lève les défauts verrouillés. Si la coupure
    /// sur défaut date de moins de 50 ms, la pompe reste à 0 jusqu'à ce que
    /// `tick_pump_protection` la relance.
    fn apply_pump(&mut self) {
        let now = self.hw.now_us();
        let pct = self.commanded_pct();
        let wanted = if pct == 0 {
            0
        } else {
            let code = self.recent_pressure(now);
            pump_duty(pct, pump_load_bar(code))
        };
        if pct == 0 {
            self.pump_cycle_active = false;
        } else if !self.pump_cycle_active {
            self.pump_cycle_active = true;
            self.pump_fault = false;
            self.pump_dry = false;
            self.send_log(
                LogCode::PumpStart,
                LogSeverity::Info,
                u16::from(pct),
                u32::from(wanted),
            );
        }
        let rearmed = now - self.pump_fault_cut_us >= PUMP_REARM_US;
        let duty = if pct == 0 || self.pump_latched() || !rearmed {
            0
        } else {
            wanted
        };
        self.set_pump_duty(duty);
        if duty > 0 && pump_target_rpm(pct) > PUMP_FAULT_MIN_RPM {
            if self.pump_drive_since_us == 0 {
                self.pump_drive_since_us = now;
            }
        } else {
            self.pump_drive_since_us = 0;
        }
        if duty == 0 {
            self.dry_since_us = 0;
        }
    }

    /// Coupe la pompe et ferme la vanne sur défaut, et verrouille `fault`
    /// jusqu'au prochain SET parti de 0.
    fn trip_pump(&mut self, fault: LogCode, arg16: u16, arg32: u32) {
        match fault {
            LogCode::PumpDry => self.pump_dry = true,
            _ => self.pump_fault = true,
        }
        self.pump_fault_cut_us = self.hw.now_us();
        self.valve_hold_deadline_us = 0;
        self.apply_pump();
        self.apply_valve();
        self.send_log(fault, LogSeverity::Error, arg16, arg32);
        self.send_status_actuators();
    }

    /// Pompe lente sous au moins 5 bar : fin d'infusion, la vanne attend la
    /// pression du groupe (`VALVE_CLOSE_BREW_END_CODE`).
    fn stops_under_pressure(&mut self) -> bool {
        let now = self.hw.now_us();
        self.hw.pump_tach().rpm(now) <= VALVE_CLOSE_BREW_END_MAX_RPM
            && self.recent_pressure(now).is_some_and(|code| {
                PRESSURE_PLAUSIBLE_CODES.contains(&code)
                    && code >= VALVE_CLOSE_BREW_END_MIN_PRESSURE_CODE
            })
    }

    /// Pression brute pour la règle de marche à sec : celle du dernier
    /// `STATUS_PRESSURE`, relue si elle a plus de 300 ms.
    fn recent_pressure(&mut self, now: i64) -> Option<i16> {
        if let Some((raw, at)) = self.pressure_cache
            && now - at <= DRY_PRESSURE_MAX_AGE_US
        {
            return raw;
        }
        let raw = self.hw.pressure_raw();
        self.pressure_cache = Some((raw, now));
        raw
    }

    /// Défaut du tachymètre et marche à sec, à chaque tick de sécurité.
    fn tick_pump_protection(&mut self) {
        let now = self.hw.now_us();
        let tach = self.hw.pump_tach();

        // Pompe retenue 50 ms après une coupure sur défaut, puis relancée.
        let pct = self.commanded_pct();
        if pct > 0 && !self.pump_latched() && self.pump_duty == 0 {
            self.apply_pump();
        }
        if self.pump_latched() {
            self.dry_since_us = 0;
            return;
        }
        // Consigne suivie avec la pression : la vitesse perdue en charge
        // change avec elle.
        if pct > 0 && self.pump_duty > 0 {
            let code = self.recent_pressure(now);
            let wanted = pump_duty(pct, pump_load_bar(code));
            if wanted != self.pump_duty {
                self.set_pump_duty(wanted);
            }
        }

        if self.pump_drive_since_us != 0
            && now - self.pump_drive_since_us > PUMP_FAULT_DRIVE_US
            && (tach.last_edge_us == 0 || now - tach.last_edge_us > PUMP_FAULT_NO_EDGE_US)
        {
            let duty = u32::from(self.pump_duty);
            self.trip_pump(LogCode::PumpFault, u16::from(pct), duty);
            return;
        }

        // Marche à sec : vitesse haute, ni impulsion Digmesa ni pression.
        let rpm = tach.rpm(now);
        let flow_edge = self.hw.flow().last_edge_us;
        let edge_arrived = flow_edge != self.dry_flow_edge_us;
        self.dry_flow_edge_us = flow_edge;
        let mut pressure = None;
        let conditions = self.dry_rule_enabled && rpm > DRY_MIN_RPM && {
            pressure = self.recent_pressure(now);
            // Absente ou invraisemblable : la pompe s'arrête plutôt que de
            // tourner à sec.
            pressure.is_none_or(|code| {
                !PRESSURE_PLAUSIBLE_CODES.contains(&code) || code < DRY_PRESSURE_MAX_CODE
            })
        };
        if !conditions {
            self.dry_since_us = 0;
        } else if edge_arrived || self.dry_since_us == 0 {
            self.dry_since_us = now;
        } else if now - self.dry_since_us >= DRY_HOLD_US {
            let code = pressure.map_or(0, |code| u32::from(code as u16));
            self.trip_pump(LogCode::PumpDry, rpm, code);
        }
    }

    /// DIMMER_COMMAND n'existe plus : ignoré, un LOG au premier reçu.
    fn on_legacy_command(&mut self, message_type: MessageType) {
        if self.legacy_command_logged {
            return;
        }
        self.legacy_command_logged = true;
        self.send_log(
            LogCode::LegacyCommandIgnored,
            LogSeverity::Warn,
            u16::from(message_type as u8),
            0,
        );
    }

    // --------------------------------------------------------- réception

    fn mark_presence(&mut self) {
        let was_lost = self.presence_lost;
        self.last_presence_rx_us = self.hw.now_us();
        self.presence_check_started_us = 0;
        self.presence_probe_count = 0;
        self.presence_lost = false;
        if was_lost {
            log::info!("présence retrouvée");
        }
    }

    /// Trame reçue du bus. On n'écoute que ce qui est adressé aux capteurs
    /// ou en broadcast, et qui vient de l'écran.
    pub fn on_frame(&mut self, frame: &Frame) {
        let Ok(id) = frame.can_id() else { return };
        if id.dest != Dest::Broadcast && id.dest != Dest::Sensors {
            return;
        }
        if id.src != Node::Screen {
            return;
        }
        // Toute trame attribuable à l'écran remet la présence à zéro. Le PING
        // ne sert donc qu'à sonder un vrai silence.
        self.mark_presence();

        let p = frame.payload();
        match id.message_type {
            // PING et PONG ne lisent pas leur charge : un PING de n'importe
            // quel DLC reçoit son PONG.
            MessageType::Ping => {
                self.mark_presence();
                self.send_pong();
            }
            MessageType::Pong => {
                self.mark_presence();
                self.ota_roundtrip_confirmed = true;
            }
            MessageType::Reset => {
                self.send_log(LogCode::RebootRequested, LogSeverity::Info, 0, 0);
                self.action = Action::Reboot;
            }
            MessageType::Stop => {
                self.force_heating_off();
                self.force_actuators_off();
                self.send_status_actuators();
                self.send_status_heating();
            }
            MessageType::Set => {
                if let Ok(payload) = SetPayload::unpack(p) {
                    self.on_set(payload);
                }
            }
            MessageType::SetHeating => {
                if let Ok(payload) = SetHeatingPayload::unpack(p) {
                    self.on_set_heating(payload);
                }
            }
            MessageType::SetHeatingPower => {
                if let Ok(payload) = SetHeatingPowerPayload::unpack(p) {
                    self.on_set_heating_power(payload);
                }
            }
            MessageType::MaintenanceValve => {
                if let Ok(payload) = MaintenanceValvePayload::unpack(p) {
                    self.on_maintenance_valve(payload);
                }
            }
            MessageType::ConfirmSensorsOta => self.on_confirm(p),
            MessageType::DimmerCommand => self.on_legacy_command(MessageType::DimmerCommand),
            MessageType::ReqStatus => {
                if let Ok(payload) = ReqStatusPayload::unpack(p) {
                    self.on_reqstatus(payload);
                }
            }
            MessageType::FlashCtrl => {
                if let Ok(payload) = FlashCtrlPayload::unpack(p) {
                    self.on_flash_ctrl(payload);
                }
            }
            MessageType::FlashData => self.on_flash_data(p),
            // STATUS_* et LOG venant du bus : rien à en faire.
            _ => {}
        }
    }

    fn on_confirm(&mut self, p: &[u8]) {
        if !self.validate {
            return;
        }
        // L'écran confirme la nouvelle image : aller-retour PING/PONG vu,
        // publications des deux états demandées, pompe et vanne au repos, et
        // la chauffe ou bien arrêtée, ou bien régulée avec un bail actif
        // (jamais une impulsion diagnostique en cours).
        if p.len() == 1
            && p[0] == HEATING_PROTOCOL_CONFIRMATION_TOKEN
            && self.ota_roundtrip_confirmed
            && self.heating_period_ms != 0
            && self.actuators_period_ms != 0
            && (!self.heater_on
                || (self.heating_power_mode && self.heating_deadline_us > self.hw.now_us()))
            && !self.valve_open
            && self.pump_pct == 0
        {
            self.ota_screen_confirmed = true;
        }
    }

    fn on_set(&mut self, payload: SetPayload) {
        if self.flash.active() {
            return;
        }
        if self.lockout_active {
            self.send_log(LogCode::CommandRefusedLocked, LogSeverity::Warn, 0, 0);
            self.send_status_actuators();
            return;
        }
        if payload.pump_pct > 100 {
            return;
        }
        // SET reste l'intention d'infusion : il reprend la main sur la
        // maintenance.
        self.end_maintenance_valve(MaintenanceValveClose::BrewSet);
        // Le niveau est l'intention reçue ; la vanne s'ouvre avec la pompe.
        // La pompe d'abord : un cycle qui part de 0 y lève les défauts, et la
        // vanne d'un cycle en défaut reste fermée. Une pompe qu'on arrête
        // garde la vanne ouverte jusqu'à son arrêt, ou en fin d'infusion
        // jusqu'à la baisse de pression du groupe (`tick_valve_hold`).
        let hold = payload.pump_pct == 0 && self.pump_duty > 0 && self.valve_output();
        self.valve_hold_on_pressure = hold && self.stops_under_pressure();
        self.valve_hold_deadline_us = if hold {
            self.hw.now_us() + VALVE_CLOSE_MAX_DELAY_US
        } else {
            0
        };
        self.valve_open = payload.pump_pct > 0;
        self.pump_pct = payload.pump_pct;
        self.apply_pump();
        self.apply_valve();
        let ttl_us = if payload.ttl_ms == 0 {
            LEASE_DEFAULT_US
        } else {
            i64::from(payload.ttl_ms) * 1000
        };
        self.lease_deadline_us = self.hw.now_us() + ttl_us;
        self.send_status_actuators();
    }

    /// Vidange : vanne seule, pompe forcée à 0, chauffe coupée pour toute la
    /// durée. Refusée pendant une infusion ; une nouvelle ouverture repart de
    /// la durée reçue, sans cumul.
    fn on_maintenance_valve(&mut self, payload: MaintenanceValvePayload) {
        if !payload.open {
            if self.maintenance_valve {
                self.end_maintenance_valve(MaintenanceValveClose::Command);
                self.force_actuators_off();
            }
            self.send_status_actuators();
            return;
        }
        if self.flash.active() || self.presence_lost {
            self.send_status_actuators();
            return;
        }
        if self.lockout_active {
            self.send_log(LogCode::CommandRefusedLocked, LogSeverity::Warn, 0, 0);
            self.send_status_actuators();
            return;
        }
        if !self.maintenance_valve && (self.valve_open || self.pump_pct > 0) {
            self.send_status_actuators();
            return;
        }
        self.force_heating_off();
        self.send_status_heating();
        self.maintenance_valve = true;
        self.pump_pct = 0;
        self.valve_open = true;
        self.apply_pump();
        self.apply_valve();
        self.lease_deadline_us = self.hw.now_us() + i64::from(payload.duration_ms) * 1000;
        self.send_log(
            LogCode::MaintenanceValveOpened,
            LogSeverity::Info,
            0,
            u32::from(payload.duration_ms),
        );
        self.send_status_actuators();
    }

    fn on_set_heating(&mut self, payload: SetHeatingPayload) {
        if !payload.on {
            self.force_heating_off();
        } else if !self.heater_on
            && !self.heating_power_mode
            && !self.lockout_active
            && !self.presence_lost
            && !self.maintenance_valve
            && !self.flash.active()
            && payload.duration_ms > 0
            && payload.duration_ms <= HEATING_MAX_DURATION_MS
        {
            self.heater_on = true;
            self.heating_deadline_us = self.hw.now_us() + i64::from(payload.duration_ms) * 1000;
            self.hw.set_heater(true);
        }
        self.send_status_heating();
    }

    /// Avance la modulation et la sortie. `true` si la sortie a changé.
    fn apply_heating_pwm(&mut self, now: i64) -> bool {
        let on = self.pwm.tick(now);
        if on == self.heater_on {
            return false;
        }
        self.heater_on = on;
        self.hw.set_heater(on);
        true
    }

    fn on_set_heating_power(&mut self, payload: SetHeatingPowerPayload) {
        if payload.lease_ms != HEATING_POWER_LEASE_MS {
            return;
        }
        if payload.power_permille == 0 {
            if self.heating_power_mode || (self.pwm.active() && !self.heater_on) {
                let now = self.hw.now_us();
                self.pwm.set_power(now, 0);
                self.heating_power_permille = 0;
                if self.heating_power_mode {
                    self.heating_deadline_us = now + i64::from(payload.lease_ms) * 1000;
                }
                self.apply_heating_pwm(now);
            } else {
                self.force_heating_off();
            }
        } else if !self.lockout_active
            && !self.presence_lost
            && !self.maintenance_valve
            && !self.flash.active()
            && (self.heating_power_mode || !self.heater_on)
        {
            let now = self.hw.now_us();
            if payload.restart_window {
                self.pwm.restart(now, payload.power_permille);
            } else {
                self.pwm.set_power(now, payload.power_permille);
            }
            self.heating_power_mode = true;
            self.heating_power_permille = payload.power_permille;
            self.heating_deadline_us = now + i64::from(payload.lease_ms) * 1000;
            self.apply_heating_pwm(now);
        }
        self.send_status_heating();
    }

    fn on_reqstatus(&mut self, payload: ReqStatusPayload) {
        match payload.target() {
            Some(MessageType::StatusPressure) => {
                self.pressure_period_ms = if payload.period_ms == 0 {
                    0
                } else {
                    payload.period_ms.max(PRESSURE_PERIOD_FLOOR_MS)
                };
                // Publie dès le prochain tick, sans attendre une période.
                self.pressure_last_sent_us = 0;
            }
            Some(MessageType::StatusFlow) => {
                self.flow_period_ms = payload.period_ms;
                self.flow_last_sent_us = 0;
            }
            Some(MessageType::StatusPump) => {
                self.pump_period_ms = if payload.period_ms == 0 {
                    0
                } else {
                    payload.period_ms.max(PUMP_PERIOD_FLOOR_MS)
                };
                self.pump_last_sent_us = 0;
            }
            Some(MessageType::StatusActuators) => {
                self.actuators_period_ms = payload.period_ms;
                self.actuators_last_sent_us = 0;
            }
            Some(MessageType::StatusHeating) => {
                self.heating_period_ms = payload.period_ms;
                self.heating_last_sent_us = 0;
            }
            Some(MessageType::StatusEnclosure) => {
                self.enclosure_period_ms = if payload.period_ms == 0 {
                    0
                } else {
                    payload.period_ms.max(ENCLOSURE_PERIOD_FLOOR_MS)
                };
                self.enclosure_last_sent_us = 0;
            }
            Some(MessageType::StatusScale) => {
                self.scale_period_ms = if payload.period_ms == 0 {
                    0
                } else {
                    payload.period_ms.max(SCALE_PERIOD_FLOOR_MS)
                };
                self.scale_last_sent_us = 0;
            }
            _ => {}
        }
    }

    // -------------------------------------------------------------- flash

    fn on_flash_ctrl(&mut self, ctrl: FlashCtrlPayload) {
        match ctrl {
            FlashCtrlPayload::Begin { image_size } => self.on_flash_begin(image_size),
            FlashCtrlPayload::End { image_crc32 } => self.on_flash_end(image_crc32),
            FlashCtrlPayload::Abort => {
                if self.flash.abort("ABORT reçu") {
                    self.send_log(LogCode::FlashFailed, LogSeverity::Warn, 0, 0);
                }
            }
            // BLOCK_ACK n'est émis que par le récepteur (nous) : rien à faire
            // si on le reçoit.
            FlashCtrlPayload::BlockAck { .. } => {}
            FlashCtrlPayload::BlockStart {
                block_number,
                block_crc16,
            } => match self.flash.block_start(block_number, block_crc16) {
                BlockStartOutcome::Replay {
                    block_number,
                    block_crc16,
                } => {
                    self.send_flash_ack(FlashCtrlPayload::BlockAck {
                        block_number,
                        block_crc16,
                    });
                }
                BlockStartOutcome::Idle | BlockStartOutcome::Next | BlockStartOutcome::Aborted => {}
            },
        }
    }

    fn on_flash_begin(&mut self, image_size: u32) {
        self.force_heating_off();
        self.force_actuators_off();
        self.send_status_heating();
        self.send_status_actuators();
        match self.flash.begin(&mut self.hw, image_size) {
            BeginOutcome::Started => {
                self.send_log(LogCode::FlashBegin, LogSeverity::Info, 0, image_size);
                self.send_flash_ack(FlashCtrlPayload::BlockAck {
                    block_number: 0,
                    block_crc16: 0,
                });
            }
            BeginOutcome::Refused | BeginOutcome::EraseFailed => {
                self.send_log(LogCode::FlashFailed, LogSeverity::Error, 0, image_size);
            }
        }
    }

    fn on_flash_data(&mut self, bytes: &[u8]) {
        match self.flash.data(&mut self.hw, bytes) {
            DataOutcome::Nothing => {}
            DataOutcome::WriteFailed { bytes_written } => {
                self.send_log(LogCode::FlashFailed, LogSeverity::Error, 0, bytes_written);
            }
            DataOutcome::BlockWritten {
                block_number,
                block_crc16,
                bytes_written,
            } => {
                self.send_log(LogCode::FlashProgress, LogSeverity::Debug, 0, bytes_written);
                self.send_flash_ack(FlashCtrlPayload::BlockAck {
                    block_number,
                    block_crc16,
                });
            }
        }
    }

    fn on_flash_end(&mut self, expected_crc32: u32) {
        match self.flash.end(&mut self.hw, expected_crc32) {
            EndOutcome::NotActive | EndOutcome::CommitFailed => {
                self.send_log(LogCode::FlashFailed, LogSeverity::Error, 0, 0);
            }
            EndOutcome::Mismatch { bytes_written } => {
                self.send_log(LogCode::FlashFailed, LogSeverity::Error, 0, bytes_written);
            }
            EndOutcome::Done => {
                self.send_log(LogCode::FlashDone, LogSeverity::Info, 0, 0);
                // L'outil n'attend qu'un FLASH_CTRL de sous-commande END en
                // retour pour considérer le transfert confirmé.
                self.send_flash_ack(FlashCtrlPayload::End { image_crc32: 0 });
                self.action = Action::Reboot;
            }
        }
    }

    // ---------------------------------------------------------------- ticks

    /// Une passe de la tâche de sécurité, toutes les 100 ms.
    pub fn tick_safety(&mut self) {
        self.tick_lease();
        self.tick_presence();
        self.tick_runtime_lockout();
        self.tick_twai_counters();
        self.tick_ota_validation();
        self.tick_flow();
        self.tick_actuators();
        self.tick_heating();
        self.tick_enclosure();
        self.tick_pump_protection();
        self.tick_valve_hold();
        self.tick_pump_status();
    }

    /// Ferme la vanne tenue après un SET à 0 dès que le tachymètre voit la
    /// pompe arrêtée, ou en fin d'infusion dès que le groupe passe sous
    /// 7,5 bar, au plus tard après `VALVE_CLOSE_MAX_DELAY_US`. La pression se
    /// relit à chaque tick : celle du dernier `STATUS_PRESSURE` peut avoir
    /// 100 ms de retard.
    fn tick_valve_hold(&mut self) {
        if self.valve_hold_deadline_us == 0 {
            return;
        }
        let now = self.hw.now_us();
        let released = if self.valve_hold_on_pressure {
            let raw = self.hw.pressure_raw();
            self.pressure_cache = Some((raw, now));
            raw.is_some_and(|code| {
                PRESSURE_PLAUSIBLE_CODES.contains(&code) && code < VALVE_CLOSE_BREW_END_CODE
            })
        } else {
            self.hw.pump_tach().rpm(now) == 0
        };
        if !released && now < self.valve_hold_deadline_us {
            return;
        }
        self.valve_hold_deadline_us = 0;
        self.apply_valve();
        self.send_status_actuators();
    }

    /// Bail : coupe les actionneurs si le SET le plus récent a expiré.
    fn tick_lease(&mut self) {
        let now = self.hw.now_us();
        if (self.heater_on || self.heating_power_mode)
            && self.heating_deadline_us != 0
            && now >= self.heating_deadline_us
        {
            if self.heating_power_mode {
                self.pwm.set_power(now, 0);
                self.heating_power_mode = false;
                self.heating_power_permille = 0;
                self.heating_deadline_us = 0;
                self.heater_on = false;
                self.hw.set_heater(false);
            } else {
                self.force_heating_off();
            }
            self.send_status_heating();
        }
        if self.lease_deadline_us == 0 {
            return;
        }
        let now = self.hw.now_us();
        if now < self.lease_deadline_us {
            return;
        }
        if !self.valve_open && self.pump_pct == 0 {
            self.lease_deadline_us = 0;
            return;
        }
        if self.maintenance_valve {
            // Fin normale d'une ouverture de maintenance, pas une perte de bail.
            self.end_maintenance_valve(MaintenanceValveClose::Duration);
            self.force_actuators_off();
            self.send_status_actuators();
            return;
        }
        self.force_actuators_off();
        self.send_log(LogCode::LeaseExpired, LogSeverity::Warn, 0, 0);
        self.send_status_actuators();
    }

    /// Après 1,5 s sans aucune trame écran, trois PING espacés de 500 ms
    /// sondent le pair ; sans réponse ni autre trafic dans ce bail, repli
    /// sécurité.
    fn tick_presence(&mut self) {
        let t = self.hw.now_us();
        if t - self.last_presence_rx_us < PRESENCE_SILENCE_BEFORE_CHECK_US {
            return;
        }
        if self.presence_check_started_us == 0 {
            self.presence_check_started_us = t;
            self.last_own_ping_us = 0;
            self.presence_probe_count = 0;
        }
        if self.presence_probe_count < 3
            && (self.presence_probe_count == 0
                || t - self.last_own_ping_us >= PRESENCE_PING_INTERVAL_US)
        {
            self.last_own_ping_us = t;
            self.send_ping(Dest::Broadcast);
            self.presence_probe_count += 1;
        }
        if !self.presence_lost && t - self.presence_check_started_us >= PRESENCE_CHECK_BAIL_US {
            self.presence_lost = true;
            self.force_heating_off();
            self.force_actuators_off();
            self.send_status_heating();
            self.send_log(LogCode::PresenceLost, LogSeverity::Warn, 0, 0);
        }
    }

    /// Plafond de 60 s de marche continue. Le compteur n'est remis à zéro que
    /// par un arrêt d'au moins 2 s : un écran qui commuterait juste avant
    /// l'échéance ne réarme rien. La vanne de maintenance n'y entre pas :
    /// pompe à 0, elle a son propre bail de 30 s.
    fn tick_runtime_lockout(&mut self) {
        let running = self.pump_pct > 0 || (self.valve_open && !self.maintenance_valve);
        let t = self.hw.now_us();

        if running {
            if self.off_since_us != 0 && (t - self.off_since_us) >= RUNTIME_REARM_GAP_US {
                self.run_start_us = t; // coupure assez longue : nouveau cycle
            } else if self.run_start_us == 0 {
                self.run_start_us = t;
            }
            self.off_since_us = 0;

            if !self.lockout_active
                && self.run_start_us != 0
                && (t - self.run_start_us) > RUNTIME_LOCKOUT_US
            {
                let activated_ms = ((t - self.run_start_us) / 1000) as u32;
                self.lockout_active = true;
                self.hw.store_lockout(true);
                self.force_heating_off();
                self.force_actuators_off();
                self.send_log(
                    LogCode::RuntimeLockoutTriggered,
                    LogSeverity::Error,
                    0,
                    activated_ms,
                );
                self.send_status_actuators();
            }
        } else if self.off_since_us == 0 {
            self.off_since_us = t;
        } else if (t - self.off_since_us) >= RUNTIME_REARM_GAP_US {
            self.run_start_us = 0;
        }
    }

    /// Compteurs d'erreur TWAI, republiés périodiquement en LOG.
    fn tick_twai_counters(&mut self) {
        let t = self.hw.now_us();
        if t - self.twai_last_log_us < TWAI_COUNTERS_LOG_PERIOD_US {
            return;
        }
        self.twai_last_log_us = t;
        let Some(c) = self.hw.twai_counters() else {
            return;
        };
        let arg16 = (u16::from(c.rx_errors) << 8) | u16::from(c.tx_errors);
        self.send_log(
            LogCode::TwaiErrorCounters,
            LogSeverity::Debug,
            arg16,
            c.bus_errors,
        );
    }

    /// Une image `NEW` ou `PENDING_VERIFY` qui ne reçoit jamais la
    /// confirmation explicite de l'écran revient en arrière d'elle-même. La
    /// présence ordinaire peut être maintenue par toute trame, mais la
    /// validation exige un aller-retour PING/PONG et des échos sûrs des
    /// actionneurs.
    fn tick_ota_validation(&mut self) {
        if !self.validate {
            // Première installation sans validation : on ne confirme jamais,
            // on redémarre au bout de 30 s, quel que soit l'état de l'image.
            if self.hw.now_us() - self.ota_pending_since_us > OTA_VALIDATION_TIMEOUT_US
                && self.action == Action::None
            {
                self.send_log(LogCode::OtaRollback, LogSeverity::Error, 0, 0);
                self.action = Action::RollbackReboot;
            }
            return;
        }
        if !self.ota_pending_verify {
            return;
        }
        if self.ota_screen_confirmed && self.hw.ota_mark_valid() {
            self.ota_pending_verify = false;
            self.send_log(LogCode::OtaValidated, LogSeverity::Info, 0, 0);
            return;
        }
        if self.hw.now_us() - self.ota_pending_since_us > OTA_VALIDATION_TIMEOUT_US
            && self.action == Action::None
        {
            self.send_log(LogCode::OtaRollback, LogSeverity::Error, 0, 0);
            self.action = Action::RollbackReboot;
        }
    }

    /// Débitmètre : lecture non bloquante du compteur incrémenté par ISR.
    fn tick_flow(&mut self) {
        if self.flow_period_ms == 0 {
            return;
        }
        let t = self.hw.now_us();
        if t - self.flow_last_sent_us < i64::from(self.flow_period_ms) * 1000 {
            return;
        }
        self.send_status_flow();
        self.flow_last_sent_us = t;
    }

    fn tick_actuators(&mut self) {
        if self.actuators_period_ms == 0 {
            return;
        }
        let t = self.hw.now_us();
        if t - self.actuators_last_sent_us < i64::from(self.actuators_period_ms) * 1000 {
            return;
        }
        self.send_status_actuators();
        self.actuators_last_sent_us = t;
    }

    fn tick_heating(&mut self) {
        let now = self.hw.now_us();
        let changed = self.heating_power_mode && self.apply_heating_pwm(now);
        if changed {
            self.send_status_heating();
        }
        if self.heating_period_ms == 0 {
            return;
        }
        let t = self.hw.now_us();
        if t - self.heating_last_sent_us < i64::from(self.heating_period_ms) * 1000 {
            return;
        }
        self.send_status_heating();
        self.heating_last_sent_us = t;
    }

    fn tick_enclosure(&mut self) {
        if self.enclosure_period_ms == 0 {
            return;
        }
        let t = self.hw.now_us();
        if t - self.enclosure_last_sent_us < i64::from(self.enclosure_period_ms) * 1000 {
            return;
        }
        self.send_status_enclosure();
        self.enclosure_last_sent_us = t;
    }

    fn tick_pump_status(&mut self) {
        if self.pump_period_ms == 0 {
            return;
        }
        let t = self.hw.now_us();
        if t - self.pump_last_sent_us < i64::from(self.pump_period_ms) * 1000 {
            return;
        }
        self.send_status_pump();
        self.pump_last_sent_us = t;
    }

    /// Fait avancer le NAU7802 d'un pas et publie `STATUS_SCALE` : en marche,
    /// chaque nouvelle conversion part si la période demandée est écoulée
    /// depuis le dernier envoi ; sinon une trame `flags = 0` par seconde.
    pub fn tick_scale(&mut self) {
        self.scale.tick(&mut self.hw);
        let conversion = self.scale.take_conversion();
        if self.scale_period_ms == 0 {
            return;
        }
        let t = self.hw.now_us();
        let since = t - self.scale_last_sent_us;
        let payload = if self.scale.is_running() {
            let Some(c) = conversion else { return };
            // Les conversions sont lues avec la gigue de la boucle (10 ms) :
            // la tolérance d'une demi-conversion garde chacune à la période
            // plancher, au lieu d'en écarter une sur deux.
            if since < i64::from(self.scale_period_ms) * 1000 - SCALE_PERIOD_TOLERANCE_US {
                return;
            }
            // ±(2^23 − 1) : pleine échelle du convertisseur.
            let saturated = c.raw.unsigned_abs() >= (1 << 23) - 1;
            StatusScalePayload {
                raw: c.raw,
                sequence: c.sequence,
                flags: StatusScalePayload::FLAG_VALID
                    | if saturated {
                        StatusScalePayload::FLAG_SATURATED
                    } else {
                        0
                    },
            }
        } else {
            if since < SCALE_ABSENT_PERIOD_US {
                return;
            }
            StatusScalePayload {
                raw: 0,
                sequence: self.scale.sequence(),
                flags: 0,
            }
        };
        self.send_message(Message::StatusScale(payload), Dest::Screen);
        self.scale_last_sent_us = t;
    }

    /// Publie `STATUS_PRESSURE` à la période demandée.
    pub fn tick_pressure(&mut self) {
        if self.pressure_period_ms == 0 {
            return;
        }
        let t = self.hw.now_us();
        if t - self.pressure_last_sent_us < i64::from(self.pressure_period_ms) * 1000 {
            return;
        }
        self.send_status_pressure();
        self.pressure_last_sent_us = self.hw.now_us();
    }
}

/// Verrou 60 s au démarrage : `(magic, actif)` à garder en RTC. Seul un
/// démarrage à froid (ou une mémoire RTC jamais initialisée) le lève ; tout
/// autre reset (logiciel, watchdog, brownout...) conserve le verrou posé.
pub fn lockout_after_boot(power_on: bool, magic_ok: bool, active: bool) -> bool {
    if power_on || !magic_ok { false } else { active }
}
