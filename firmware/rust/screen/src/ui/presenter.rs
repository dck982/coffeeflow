//! Présentation et gestes partagés entre la carte et le simulateur. Le cœur
//! reste seul responsable des refus, des actionneurs et de la persistance.

use super::{AppWindow, Segment, Tile};
use alloc::{format, rc::Rc, string::String, vec::Vec};
use brew::{Control, Exit, Kind, Level, Measure, Op, Over, Phase, Profile};
use screen_core::{
    config::{self, Config},
    core::{
        Action, ActionCommand, ActionSource, ActionStatus, Input, Reply, STEAM_TARGET_MAX_C,
        STEAM_TARGET_MIN_C,
    },
    guided::{self, Hint, Screen},
    scale_cell::{CalibrationNote, ScaleSource},
    snapshot::{CycleState, Freshness, Snapshot, brew_ready},
};
use slint::{Color, Model, ModelRc, SharedString, VecModel};

/// Demande locale à exécuter par l'assemblage, après le traitement des gestes.
#[derive(Debug, Clone, PartialEq)]
pub enum UiRequest {
    Core(Input),
    RestartLcd,
}

/// Quatre groupes espacés : chacun revient à 4 Hz, même si le rendu est lent.
/// Un retard ne provoque jamais une rafale de rattrapage sur le framebuffer.
#[derive(Default)]
pub struct Refresh {
    next_us: u64,
    group: u8,
}
impl Refresh {
    pub fn due(&mut self, now_us: u64) -> Option<u8> {
        if now_us < self.next_us {
            return None;
        }
        let group = self.group;
        self.group = (self.group + 1) % 4;
        self.next_us = (now_us / 62_500).saturating_add(1).saturating_mul(62_500);
        Some(group)
    }
    pub fn invalidate(&mut self) {
        self.next_us = 0;
    }
}

/// Navigation locale ; aucune transition ne lance de cycle implicitement.
#[derive(Default)]
pub struct Presenter {
    pub page: i32,
    pub settings_page: usize,
    editor: Option<usize>,
    editor_value: String,
    editor_error: String,
    editor_fresh: bool,
    /// Le pavé vient de l'accueil (poids cible), pas des réglages.
    editor_home: bool,
    menu: usize,
    confirm: bool,
    /// Fenêtre de choix entre l'infusion directe et l'infusion guidée.
    brew_choice: bool,
    last_touch_us: u64,
    /// Page et cycle du rendu précédent, pour rafraîchir le contenu dès le
    /// premier rendu d'une nouvelle page plutôt qu'au passage de son groupe.
    shown: Option<(i32, CycleState)>,
    pub refresh: Refresh,
}

fn core_action(action: Action) -> UiRequest {
    UiRequest::Core(Input::Action {
        command: ActionCommand::new(action),
        source: ActionSource::Ui,
    })
}
fn number(v: f32, digits: usize, unit: &str) -> String {
    if !v.is_finite() {
        return "-".into();
    }
    format!("{v:.digits$}{unit}").replace('.', ",")
}
/// Une purge serait acceptée : capteurs vivants, pas de verrou, pompe prête,
/// pas de cycle ni de capture en récupération. La chauffe n'entre pas en
/// compte : le guide attend lui-même la température.
fn purge_ready(s: &Snapshot) -> bool {
    s.sensors_alive
        && !s.lockout
        && s.pump_ready
        && s.cycle_state == CycleState::Idle
        && !s.capture_cooldown
}
/// Raison pour laquelle l'infusion directe ne part pas, vide si elle peut.
fn brew_warning(s: &Snapshot, c: &Config) -> &'static str {
    if !s.pump_ready {
        if s.pump_dry {
            "pompe à sec — remplir le réservoir"
        } else if s.pump_fault {
            "défaut de pompe"
        } else {
            "pompe pas prête"
        }
    } else if !s.scale_present {
        "balance absente"
    } else if !c.heating_enabled {
        "chauffage désactivé"
    } else if !s.brew_temperature_ready {
        "chaudière en chauffe"
    } else {
        ""
    }
}
fn refusal_text(status: ActionStatus) -> &'static str {
    match status {
        ActionStatus::Locked => "verrou de sécurité",
        ActionStatus::PumpNotReady => "pompe pas prête",
        ActionStatus::BusLost | ActionStatus::Unavailable => "module interne injoignable",
        ActionStatus::CycleActive => "un cycle est en cours",
        ActionStatus::NoScale => "balance absente",
        ActionStatus::InvalidValue => "valeur hors limites",
        _ => "commande refusée",
    }
}
/// Température sans décimale quand elle est entière : « 87 », « 87,5 ».
/// Le mode vapeur serait accepté : mêmes conditions que dans le cœur, sauf
/// la mise à jour, qui masque déjà l'accueil.
fn steam_ready(s: &Snapshot, c: &Config) -> bool {
    c.heating_enabled
        && s.sensors_alive
        && !s.lockout
        && s.cycle_state == CycleState::Idle
        && !s.maintenance_valve_open
        && !s.guided.active
}
fn degrees(v: f32) -> String {
    if (v - (v + 0.5) as i32 as f32).abs() < 0.05 {
        format!("{v:.0}")
    } else {
        number(v, 1, "")
    }
}
/// Ligne de recette : « 7,5 g → 20 g · LM1 41 mm · 90 °C ». Sans dose, elle
/// commence au poids ; sans panier, ce segment saute.
fn recipe(p: &Profile) -> String {
    let weight = p.target_weight_g().map_or_else(|| "-".into(), degrees);
    let mut text = match p.dose_g {
        Some(dose) => format!("{} g → {} g", degrees(dose), weight),
        None => format!("{weight} g"),
    };
    if !p.basket.is_empty() {
        text.push_str(" · ");
        text.push_str(&p.basket);
    }
    text.push_str(&format!(" · {} °C", degrees(p.temperature_c)));
    text
}
/// Nombre à deux décimales au plus, sans zéro final : « 9 », « 2,8 », « 2,75 ».
fn trimmed(v: f32) -> String {
    let mut text = format!("{v:.2}");
    while text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    text.replace('.', ",")
}
/// Pression avec une décimale au moins, deux si le pas l'exige : « 9,0 », « 2,75 ».
fn pressure_text(v: f32) -> String {
    let text = trimmed(v);
    if text.contains(',') {
        text
    } else {
        format!("{text},0")
    }
}
fn pressure_level(level: Level) -> String {
    match level {
        Level::Hold => "tenue".into(),
        Level::Value(v) => format!("{} bar", pressure_text(v)),
    }
}
fn flow_level(level: Level) -> String {
    match level {
        Level::Hold => "tenue".into(),
        Level::Value(v) => format!("{} ml/s", trimmed(v)),
    }
}
/// Consigne d'une phase : « 9,0 bar · ≤ 9 ml/s », « 2,8 ml/s · ≤ 2,75 bar »,
/// « pompe arrêtée », suivie de « → en 2,5 s » quand une transition la rejoint.
fn setpoint_text(phase: &Phase) -> String {
    let pump = &phase.pump;
    let mut text = match pump.control {
        Control::Off => return "pompe arrêtée".into(),
        Control::Pressure => {
            let mut t = pump.pressure_bar.map_or_else(String::new, pressure_level);
            if let Some(limit) = pump.flow_ml_s {
                t.push_str(" · ≤ ");
                t.push_str(&flow_level(limit));
            }
            t
        }
        Control::Flow => {
            let mut t = pump.flow_ml_s.map_or_else(String::new, flow_level);
            if let Some(limit) = pump.pressure_bar {
                t.push_str(" · ≤ ");
                t.push_str(&pressure_level(limit));
            }
            t
        }
    };
    if let Some(t) = &phase.transition {
        let unit = match t.over {
            Over::Time => " s",
            Over::Weight => " g",
            Over::Pumped => " ml",
        };
        if t.length > 0.0 {
            text.push_str(&format!(" → en {}{unit}", trimmed(t.length)));
        } else {
            text.push_str(" → sur la phase");
        }
    }
    text
}
fn exit_text(e: &Exit) -> String {
    let op = match e.op {
        Op::Gte => "≥",
        Op::Lte => "≤",
    };
    match e.measure {
        Measure::Weight => format!("{op} {} g", trimmed(e.value)),
        Measure::Ratio => format!("{op} × {}", trimmed(e.value)),
        Measure::Pressure => format!("{op} {} bar", pressure_text(e.value)),
        Measure::Flow => format!("{op} {} ml/s", trimmed(e.value)),
        Measure::Pumped => format!("{op} {} ml", trimmed(e.value)),
    }
}
/// Conditions de fin, la durée en dernier : « ≥ 0,8 bar · 10 s ».
fn exits_text(phase: &Phase) -> String {
    let mut text = String::new();
    for e in &phase.exits {
        text.push_str(&exit_text(e));
        text.push_str(" · ");
    }
    text.push_str(&format!("{} s", trimmed(phase.duration_s)));
    text
}
/// Teinte de la frise (0 pré-chauffe, 5 gouttes) d'un type de phase.
fn kind_tone(kind: Kind) -> i32 {
    match kind {
        Kind::Filling => 1,
        Kind::Preinfusion => 2,
        Kind::Ramp => 3,
        Kind::Brew => 4,
    }
}
/// Titre d'une phase du profil, ou le nom de son type si le nom manque.
fn kind_title(state: CycleState) -> &'static str {
    match state {
        CycleState::Filling => "remplissage",
        CycleState::Preinfusion => "pré-infusion",
        _ => "infusion",
    }
}
/// Texte de la consigne ; `ConnectScale` change de verbe selon que la
/// balance est attendue pour la première fois ou qu'elle a été perdue.
fn hint_text(hint: Hint, screen: Screen, c: &Config) -> String {
    match hint {
        Hint::ConnectScale if screen == Screen::Rinse => "connectez la balance".into(),
        Hint::ConnectScale => "reconnectez la balance".into(),
        Hint::WaitRinseTemp => format!("attendez {} °C", degrees(c.brew_temperature_c() - 5.0)),
        Hint::PlaceCup => "installez le porte-filtre et placez une tasse pour le rinçage".into(),
        Hint::PressNextRinse => "appuyez sur suivant pour le rinçage du porte-filtre".into(),
        Hint::CupRemovedEarly => "avez-vous enlevé la tasse ? replacez-la pour continuer".into(),
        Hint::WaitSetpoint => {
            "laissez la tasse et le porte-filtre en place, attendez la consigne".into()
        }
        Hint::Prepare => "videz et rincez la tasse, séchez le porte-filtre, préparez la galette, replacez le porte-filtre et la tasse vide".into(),
        Hint::WaitBrewTemp => "attendez la consigne".into(),
        Hint::PressStart => "appuyez sur démarrer".into(),
    }
}
/// Consigne affichée après la température pendant les attentes du guide :
/// « → 92° ». Vide ailleurs.
fn guided_target(v: &guided::View, c: &Config) -> String {
    if !v.purging && matches!(v.hint, Hint::WaitSetpoint | Hint::WaitBrewTemp) {
        format!("→ {}°", degrees(c.brew_temperature_c()))
    } else {
        String::new()
    }
}
fn tile(name: &str, value: String, detail: &str, enabled: bool, tone: i32) -> Tile {
    Tile {
        name: name.into(),
        value: value.into(),
        detail: detail.into(),
        aside: "".into(),
        enabled,
        tone,
    }
}
// Remplacer le modèle recrée les éléments du `for` Slint, et avec eux leur
// TouchArea : un appui en cours pendant un rafraîchissement perdrait son clic.
// On réécrit donc seulement les lignes changées du modèle déjà en place.
fn sync<T: Clone + PartialEq + 'static>(
    current: ModelRc<T>,
    rows: Vec<T>,
    replace: impl FnOnce(ModelRc<T>),
) {
    match current.as_any().downcast_ref::<VecModel<T>>() {
        Some(m) if m.row_count() == rows.len() => {
            for (i, row) in rows.into_iter().enumerate() {
                if m.row_data(i).as_ref() != Some(&row) {
                    m.set_row_data(i, row);
                }
            }
        }
        _ => replace(Rc::new(VecModel::from(rows)).into()),
    }
}
fn hex(v: u32) -> Color {
    Color::from_rgb_u8((v >> 16) as u8, (v >> 8) as u8, v as u8)
}
/// Build `DESK_WITHOUT_SENSORS=1` : sur le bureau, sans bus CAN, l'écran
/// « module interne injoignable » ne recouvre plus l'interface et les touches
/// répondent, pour en parcourir les pages. Le cœur refuse toujours la pompe et
/// la vanne sans capteurs.
const DESK_WITHOUT_SENSORS: bool = option_env!("DESK_WITHOUT_SENSORS").is_some();

// États des pastilles du diagnostic, repris tels quels de `tone` par le Slint.
const DIAG_VALID: i32 = 0;
const DIAG_WARN: i32 = 1;
const DIAG_ERROR: i32 = 2;
const DIAG_DISABLED: i32 = 3;

fn diag_state(valid: bool, fresh: Freshness) -> i32 {
    match (valid, fresh) {
        (false, _) | (_, Freshness::Missing) => DIAG_ERROR,
        (_, Freshness::Stale) => DIAG_WARN,
        _ => DIAG_VALID,
    }
}
fn diag_detail(state: i32) -> &'static str {
    match state {
        DIAG_VALID => "valide",
        DIAG_WARN => "périmé",
        _ => "absent",
    }
}
fn diag_tile(name: &str, state: i32, value: String, detail: &str) -> Tile {
    tile(name, value, detail, true, state)
}
/// Comme le C++ : « 12 erreurs », « 1,2 K erreurs », « 34 K erreurs »,
/// « 1,3 M erreurs », « 12 M erreurs ».
fn error_count(n: u64) -> String {
    match n {
        0..1000 => format!("{n} erreur{}", if n == 1 { "" } else { "s" }),
        1000..10_000 => {
            let tenths = (n + 50) / 100;
            format!("{},{} K erreurs", tenths / 10, tenths % 10)
        }
        10_000..1_000_000 => format!("{} K erreurs", (n + 500) / 1000),
        1_000_000..10_000_000 => {
            let tenths = (n + 50_000) / 100_000;
            format!("{},{} M erreurs", tenths / 10, tenths % 10)
        }
        _ => format!("{} M erreurs", (n + 500_000) / 1_000_000),
    }
}
/// Octets jusqu'à 9999, puis kibioctets entiers.
fn memory_size(bytes: u32) -> String {
    if bytes < 10_000 {
        format!("{bytes} o")
    } else {
        format!("{} K", bytes / 1024)
    }
}

// Réglages modifiables au pavé : les numéros indexent `NAMES` et `UNITS`.
const PREHEAT: usize = 0;
const STOP_LEAD: usize = 1;
const PUMP_MAX: usize = 2;
const PURGE_PUMP: usize = 3;
const PURGE_MAX: usize = 4;
const TARGET_WEIGHT: usize = 5;
const NAMES: [&str; 6] = [
    "précharge chauffe",
    "anticipation d'arrêt",
    "plafond de pompe",
    "pompe purge",
    "purge max",
    "poids cible",
];
const UNITS: [&str; 6] = ["s", "g", "%", "%", "s", "g"];
// Six tuiles par onglet : « infusion », puis « machine » (100 et plus : actions
// de la page, 999 : case vide).
const EDITS: [[usize; 6]; 2] = [
    [PREHEAT, STOP_LEAD, PUMP_MAX, 999, 999, 999],
    [102, 103, 104, 105, PURGE_PUMP, PURGE_MAX],
];
fn decimal(e: usize) -> bool {
    matches!(e, PREHEAT | STOP_LEAD | TARGET_WEIGHT)
}
fn digits(e: usize) -> usize {
    usize::from(decimal(e))
}
fn tile_value(c: &Config, e: usize) -> String {
    number(value(c, e), digits(e), &format!(" {}", UNITS[e]))
}
fn value(c: &Config, e: usize) -> f32 {
    match e {
        PREHEAT => c.brew_preheat_time_s,
        STOP_LEAD => c.profile.stop_lead_g,
        PUMP_MAX => c.brew_pump_max_pct as f32,
        PURGE_PUMP => c.purge_pump_pct as f32,
        PURGE_MAX => c.purge_max_s as f32,
        TARGET_WEIGHT => c.profile.target_weight_g().unwrap_or(f32::NAN),
        _ => 0.0,
    }
}
/// Réglages globaux : le profil (anticipation, poids cible) passe par une
/// action du cœur, pas par la configuration.
fn set_value(c: &mut Config, e: usize, v: f32) {
    match e {
        PREHEAT => c.brew_preheat_time_s = v,
        PUMP_MAX => c.brew_pump_max_pct = v as u8,
        PURGE_PUMP => c.purge_pump_pct = v as u8,
        PURGE_MAX => c.purge_max_s = v as u16,
        _ => {}
    }
}
/// Plus proche multiple de 0,5 g.
fn half_gram(v: f32) -> f32 {
    ((v * 2.0 + 0.5) as i32) as f32 / 2.0
}

// Le fuseau de la machine suit les règles CET/CEST : dernier dimanche de
// mars/octobre à 01:00 UTC. L'UI ne dépend ainsi pas de libc sur la carte.
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    (y + i64::from(month <= 2), month, day)
}
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = year - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * m + 2) / 5 + day - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}
fn local_parts(unix_s: i64) -> (i64, i64, i64, i64) {
    let (year, _, _) = civil(unix_s.div_euclid(86400));
    let last_sunday = |month| {
        let last = days_from_civil(year, month, 31);
        last - (last + 4).rem_euclid(7)
    };
    let start = last_sunday(3) * 86400 + 3600;
    let end = last_sunday(10) * 86400 + 3600;
    let local = unix_s
        + if unix_s >= start && unix_s < end {
            7200
        } else {
            3600
        };
    let (_, month, day) = civil(local.div_euclid(86400));
    let seconds = local.rem_euclid(86400);
    (month, day, seconds / 3600, seconds % 3600 / 60)
}
/// Heure locale de l'écran ; chaîne vide avant la synchronisation SNTP.
pub fn clock_text(unix_s: Option<i64>) -> String {
    unix_s.map_or_else(String::new, |s| {
        let (_, _, hour, minute) = local_parts(s);
        format!("{hour:02}:{minute:02}")
    })
}
/// Date et heure de départ, dans le même fuseau que le bandeau.
pub fn shot_date_text(unix_s: i64) -> String {
    if unix_s <= 0 {
        return String::new();
    }
    let (month, day, hour, minute) = local_parts(unix_s);
    format!("{day:02}/{month:02} · {hour:02}:{minute:02}")
}

impl Presenter {
    /// Chaque appui physique réveille l'écran, même sur une zone sans bouton.
    pub fn note_touch(&mut self, now_us: u64) {
        self.last_touch_us = now_us;
    }
    fn edit(&mut self, e: usize, c: &Config) {
        self.editor = Some(e);
        self.editor_value = number(value(c, e), digits(e), "");
        self.editor_error.clear();
        self.editor_fresh = true;
        self.page = 5;
    }
    /// Traite les callbacks `command` de Slint. Le résultat doit être transmis
    /// au cœur avec la même horloge que l'instantané, puis `feedback` reçoit
    /// son refus éventuel. La purge libérée est toujours transmise, même si
    /// une faute vient de préempter l'écran.
    #[allow(
        clippy::large_stack_frames,
        reason = "documents Slint et instantanés temporaires, moins de 4 Ko par appel sur une pile d’au moins 16 Ko"
    )]
    pub fn command(
        &mut self,
        id: i32,
        payload: &str,
        now_us: u64,
        s: &Snapshot,
        c: &Config,
    ) -> Option<UiRequest> {
        self.note_touch(now_us);
        self.refresh.invalidate();
        let i = payload.parse::<usize>().unwrap_or(0);
        if id == 3 {
            return Some(core_action(Action::PurgeRelease));
        }
        if s.lockout
            || s.flash_active
            || s.provisioning
            || (!s.sensors_alive && s.screen_uptime_s >= 2 && !DESK_WITHOUT_SENSORS)
        {
            return None;
        }
        if s.cycle_state.is_active() && !matches!(id, 9 | 20 | 25) {
            return None;
        }
        // En vapeur, l'accueil n'offre que la consigne et la sortie ; un appui
        // résiduel sur une touche de l'accueil normal reste sans effet.
        if s.steam_active && matches!(id, 1 | 2 | 5 | 21 | 22 | 26 | 27) {
            return None;
        }
        match id {
            1 => {
                self.brew_choice = false;
                Some(core_action(Action::StartBrew))
            }
            2 => Some(core_action(Action::PurgePress)),
            4 => {
                self.page = 4;
                None
            }
            5 => {
                self.editor_home = true;
                self.edit(TARGET_WEIGHT, c);
                None
            }
            6 | 7 if s.steam_active => {
                let d = if id == 6 { -1.0 } else { 1.0 };
                let next = (s.steam_target_c + d).clamp(STEAM_TARGET_MIN_C, STEAM_TARGET_MAX_C);
                Some(core_action(Action::SetSteamTarget(next)))
            }
            6 | 7 => {
                let grams = c.profile.target_weight_g()?;
                let d = if id == 6 { -0.5 } else { 0.5 };
                let (min, max, _) = config::bounds::TARGET_WEIGHT_G;
                let next = half_gram(grams + d).clamp(min, max);
                Some(core_action(Action::SetTargetWeight(next)))
            }
            8 => {
                self.page = 3;
                None
            }
            9 => Some(core_action(if s.cycle_state == CycleState::Finished {
                Action::DismissSummary
            } else {
                Action::StopBrew
            })),
            10 => {
                self.page = if self.page == 5 && !self.editor_home {
                    3
                } else if matches!(self.page, 5 | 9) {
                    0
                } else if self.page == 7 {
                    4
                } else {
                    0
                };
                self.editor = None;
                None
            }
            11 => Some(UiRequest::Core(Input::WifiEnabled(!s.wifi_enabled))),
            12 => {
                self.settings_page = i.min(1);
                None
            }
            13 if i < 6 => {
                let e = EDITS[self.settings_page][i];
                match e {
                    0..=4 => {
                        self.editor_home = false;
                        self.edit(e, c);
                    }
                    102 => self.confirm = true,
                    104 => return Some(UiRequest::RestartLcd),
                    _ => {}
                }
                None
            }
            14 => {
                if let Some(e) = self.editor {
                    if payload == "back" {
                        self.editor_value.pop();
                        self.editor_fresh = false;
                    } else if payload == "," {
                        if decimal(e) {
                            // La virgule remplace aussi la valeur initiale,
                            // qui porte déjà la sienne : « 20,0 ».
                            if self.editor_fresh {
                                self.editor_value.clear();
                            }
                            if !self.editor_value.contains(',') {
                                if self.editor_value.is_empty() {
                                    self.editor_value.push('0');
                                }
                                self.editor_value.push(',');
                            }
                            self.editor_fresh = false;
                        }
                    } else if payload.len() == 1 && payload.as_bytes()[0].is_ascii_digit() {
                        if self.editor_fresh {
                            self.editor_value.clear();
                            self.editor_fresh = false;
                        }
                        if self.editor_value.len() < 7 {
                            self.editor_value.push_str(payload);
                        }
                    }
                    self.editor_error.clear();
                }
                None
            }
            15 => {
                let e = self.editor?;
                let Ok(v) = self.editor_value.replace(',', ".").parse::<f32>() else {
                    self.editor_error = "valeur invalide".into();
                    return None;
                };
                if !v.is_finite()
                    || v < 0.0
                    || (!decimal(e) && v != v as u32 as f32)
                    || (!decimal(e) && v > 255.0)
                {
                    self.editor_error = "valeur hors limites".into();
                    return None;
                }
                if matches!(e, STOP_LEAD | TARGET_WEIGHT) {
                    let valid = if e == STOP_LEAD {
                        config::profile_with_stop_lead(&c.profile, v).is_some()
                    } else {
                        config::profile_with_target_weight(&c.profile, v).is_some()
                    };
                    if !valid {
                        self.editor_error = "valeur hors limites".into();
                        return None;
                    }
                    return Some(core_action(if e == STOP_LEAD {
                        Action::SetStopLead(v)
                    } else {
                        Action::SetTargetWeight(v)
                    }));
                }
                let mut candidate = c.clone();
                set_value(&mut candidate, e, v);
                if config::validate(&candidate).is_some() {
                    self.editor_error = "valeur hors limites".into();
                    return None;
                }
                Some(UiRequest::Core(Input::PutConfig(candidate)))
            }
            16 if matches!(i, 4..=5 | 7) => {
                self.menu = i;
                self.page = 7;
                None
            }
            18 => match self.menu {
                4 => Some(core_action(if i == 0 {
                    Action::OpenMaintenanceValve
                } else {
                    Action::CloseMaintenanceValve
                })),
                5 => {
                    let mut c = c.clone();
                    c.heating_enabled = i == 0;
                    Some(UiRequest::Core(Input::PutConfig(c)))
                }
                7 => Some(core_action(if i == 0 {
                    Action::ScaleCalibrateZero
                } else {
                    Action::ScaleCalibrateMass
                })),
                _ => None,
            },
            19 => {
                self.confirm = false;
                if i == 1 {
                    Some(UiRequest::Core(Input::ForgetNetwork))
                } else {
                    None
                }
            }
            20 => None,
            21 => {
                self.brew_choice = purge_ready(s) && s.scale_present;
                None
            }
            22 => {
                self.brew_choice = false;
                Some(core_action(Action::GuidedOpen))
            }
            23 => {
                self.brew_choice = false;
                None
            }
            24 => Some(core_action(Action::GuidedNext)),
            25 => Some(core_action(Action::GuidedQuit)),
            26 => {
                self.page = 9;
                None
            }
            27 => {
                self.brew_choice = false;
                Some(core_action(Action::SteamEnter))
            }
            28 => Some(core_action(Action::SteamExit)),
            _ => None,
        }
    }
    /// Affiche le refus sans fermer prématurément l'éditeur ou le menu.
    pub fn feedback(&mut self, reply: Reply) {
        match reply {
            Reply::Config(r) if r.status == config::ConfigStatus::Ok => {
                if self.page == 5 {
                    self.page = if self.editor_home { 0 } else { 3 };
                    self.editor = None;
                } else if self.page == 7 {
                    self.page = 4;
                }
            }
            Reply::Config(r) => {
                self.editor_error = if r.status == config::ConfigStatus::StorageError {
                    "enregistrement impossible"
                } else {
                    "modification refusée pendant un cycle"
                }
                .into()
            }
            Reply::Action(r) if r.status == ActionStatus::Ok => {
                if self.page == 5 {
                    self.page = if self.editor_home { 0 } else { 3 };
                    self.editor = None;
                }
            }
            Reply::Action(r) => {
                self.editor_error = if self.page == 5 && r.status == ActionStatus::Unavailable {
                    "enregistrement impossible"
                } else {
                    refusal_text(r.status)
                }
                .into()
            }
            _ => {}
        }
    }
    /// Rafraîchit les priorités immédiatement, et un seul groupe de valeurs.
    /// Appeler avant chaque rendu, sur le même cœur que Slint.
    pub fn update(
        &mut self,
        app: &AppWindow,
        now_us: u64,
        s: &Snapshot,
        c: &Config,
        provisioning_ssid: &str,
        wall_clock_text: &str,
    ) {
        // Le guide prime sur la page de purge : ses rinçages sont des purges.
        let cycle = if s.guided.active {
            Some(8)
        } else {
            match s.cycle_state {
                CycleState::Purge => Some(2),
                CycleState::Idle => None,
                _ if s.shot.active => Some(1),
                _ => Some(2),
            }
        };
        if let Some(page) = cycle {
            self.page = page;
        } else if matches!(self.page, 1 | 2 | 8) {
            self.page = 0;
        }
        if self.page != 0 || !purge_ready(s) {
            self.brew_choice = false;
        }
        app.set_page(self.page);
        app.set_settings_page(self.settings_page as i32);
        self.fullscreen(app, s, provisioning_ssid);
        let idle_s = now_us.saturating_sub(self.last_touch_us) / 1_000_000;
        app.set_standby(
            !s.cycle_state.is_active()
                && !s.flash_active
                && !s.provisioning
                && idle_s >= c.standby_after_s as u64,
        );
        app.set_standby_offset(((idle_s % 120) as i32 - 60).abs() - 30);
        app.set_confirm_visible(self.confirm);
        app.set_brew_choice_visible(self.brew_choice);
        app.set_confirm_title("réinitialiser le réseau".into());
        app.set_confirm_body("effacer les identifiants wifi enregistrés ?".into());
        let shown = (self.page, s.cycle_state);
        let changed = self.shown.replace(shown) != Some(shown);
        let due = self.refresh.due(now_us);
        match due {
            Some(0) => self.status(app, s, c, wall_clock_text),
            Some(1) => self.content(app, s, c),
            Some(2) => self.diagnostics(app, s, c),
            Some(3) => self.settings(app, c),
            _ => {}
        }
        // Sinon la page de purge garde un instant le poids calculé à l'arrêt,
        // celui d'une balance perdue tasse retirée : un grand nombre négatif.
        if changed && due != Some(1) {
            self.content(app, s, c);
        }
    }
    fn fullscreen(&mut self, app: &AppWindow, s: &Snapshot, ssid: &str) {
        let (title, body, fault, progress) = if s.lockout {
            ("verrou de sécurité", "la pompe est restée en marche plus de 60 s. couper la machine à l'interrupteur principal, puis la rallumer".into(),true,false)
        } else if s.flash_active {
            // Avant « injoignable » : un flash reste suivi même sans capteurs,
            // c'est souvent pour les réparer qu'on flashe.
            (
                "mise à jour",
                format!(
                    "{} · {} / {} octets\nne pas couper la machine",
                    match s.flash_target {
                        screen_core::snapshot::FlashTarget::Screen => "écran",
                        screen_core::snapshot::FlashTarget::Sensors => "capteurs",
                        _ => "firmware",
                    },
                    s.flash_bytes_done,
                    s.flash_bytes_total
                ),
                false,
                true,
            )
        } else if !s.sensors_alive && s.screen_uptime_s >= 3 && !DESK_WITHOUT_SENSORS {
            (
                "module interne injoignable",
                "le module interne ne répond plus. les commandes de pompe et de vanne sont coupées"
                    .into(),
                true,
                false,
            )
        } else if s.screen_uptime_s < 2 {
            ("coffeeflow", String::new(), false, false)
        } else if s.provisioning {
            (
                "configuration wifi",
                format!("connectez-vous au réseau {ssid}\net entrez vos identifiants"),
                false,
                false,
            )
        } else {
            ("", String::new(), false, false)
        };
        let visible = !title.is_empty();
        if visible && !s.cycle_state.is_active() {
            self.page = 0;
        }
        app.set_full_visible(visible);
        app.set_full_title(title.into());
        app.set_full_body(body.into());
        app.set_full_fault(fault);
        app.set_full_progress(progress);
        if progress {
            app.set_progress(s.flash_bytes_done as f32 / s.flash_bytes_total.max(1) as f32);
        }
    }
    fn status(&self, app: &AppWindow, s: &Snapshot, c: &Config, clock: &str) {
        app.set_version(
            format!(
                "v{}.{}.{}",
                s.screen_version_major, s.screen_version_minor, s.screen_version_patch
            )
            .into(),
        );
        app.set_clock(if s.time_known {
            clock.into()
        } else {
            "".into()
        });
        app.set_weight(if s.scale_present {
            number(s.weight_g, 1, " g").into()
        } else {
            SharedString::default()
        });
        app.set_pressure(if s.pressure_valid {
            number(s.pressure_bar, 1, " bar").into()
        } else {
            "-".into()
        });
        // En vapeur, la consigne se rapporte à la sonde : le bandeau montre la
        // sonde, pour ne pas afficher deux températures à 14 °C d'écart.
        let cold = !s.steam_active && s.boiler_temperature_c < 50.0;
        let (temp, target) = if s.steam_active {
            (s.boiler_sensor_temperature_c, s.steam_target_c)
        } else if cold {
            (
                s.boiler_sensor_temperature_c.min(50.0),
                c.brew_temperature_c(),
            )
        } else {
            (s.boiler_temperature_c, c.brew_temperature_c())
        };
        app.set_temperature(if s.boiler_temperature_valid {
            number(temp, 1, "°").into()
        } else {
            "-".into()
        });
        let color = if !s.boiler_temperature_valid {
            0x6B615A
        } else if cold {
            0xA485D0
        } else if temp > target + 1.0 {
            0xB9412F
        } else if s.brew_temperature_ready || (s.steam_active && temp >= target - 1.0) {
            0x4CAF50
        } else if temp >= target - 5.0 {
            0x849B82
        } else {
            0x4A9BB5
        };
        let color = hex(color);
        app.set_temperature_color(if s.boiler_temperature_freshness == Freshness::Stale {
            Color::from_argb_u8(128, color.red(), color.green(), color.blue())
        } else {
            color
        });
        app.set_heating((s.heating_power_pct / 100.0).clamp(0.0, 1.0));
        app.set_wifi_enabled(s.wifi_enabled);
        app.set_wifi_connected(
            s.network_state == screen_core::snapshot::NetworkState::StaConnected,
        );
    }
    /// Page du guide : illustration, étape, consigne et valeur utile.
    fn guided(&self, app: &AppWindow, s: &Snapshot, c: &Config) {
        let v = &s.guided;
        let temperature = number(s.boiler_temperature_c, 1, "°");
        let weight = if s.scale_present {
            number(s.weight_g, 1, " g")
        } else {
            String::new()
        };
        // Pendant le rinçage, la consigne de l'écran inviterait encore à
        // appuyer sur suivant.
        let hint = if v.purging {
            "rinçage du porte-filtre en cours".into()
        } else {
            hint_text(v.hint, v.screen, c)
        };
        app.set_guided_step(match v.screen {
            Screen::Rinse => 0,
            Screen::Wait => 1,
        });
        app.set_guided_image(match (v.screen, v.hint) {
            (Screen::Rinse, _) => 0,
            (Screen::Wait, Hint::Prepare | Hint::WaitBrewTemp | Hint::PressStart) => 2,
            (Screen::Wait, _) => 1,
        });
        app.set_guided_cup_recognized(v.cup_recognized);
        app.set_guided_hint_long(hint.chars().count() > 60);
        app.set_guided_hint(hint.into());
        let hot = matches!(
            v.hint,
            Hint::WaitRinseTemp | Hint::WaitSetpoint | Hint::WaitBrewTemp | Hint::PressStart
        );
        app.set_guided_value(if v.purging {
            number(v.purge_elapsed_ms as f32 / 1000.0, 1, " s").into()
        } else if v.hint == Hint::ConnectScale {
            SharedString::default()
        } else if hot {
            temperature.into()
        } else {
            weight.into()
        });
        app.set_guided_value_hot(hot && !v.purging);
        app.set_guided_target(guided_target(v, c).into());
        app.set_guided_aside(
            if v.screen == Screen::Wait && v.hint == Hint::WaitSetpoint {
                format!(
                    "depuis le rinçage\n{}:{:02}",
                    v.since_rinse_s / 60,
                    v.since_rinse_s % 60
                )
                .into()
            } else {
                SharedString::default()
            },
        );
        app.set_guided_purging(v.purging);
        app.set_guided_enabled(v.button_enabled);
        app.set_guided_refusal(v.refusal.map_or("", refusal_text).into());
    }
    #[allow(
        clippy::large_stack_frames,
        reason = "documents Slint et instantanés temporaires, moins de 4 Ko par appel sur une pile d’au moins 16 Ko"
    )]
    fn content(&self, app: &AppWindow, s: &Snapshot, c: &Config) {
        let weight = c.profile.target_weight_g();
        let (min, max, _) = config::bounds::TARGET_WEIGHT_G;
        app.set_target(number(weight.unwrap_or(f32::NAN), 1, " g").into());
        app.set_brew_label(
            format!("infuser · {} g", weight.map_or_else(|| "-".into(), degrees)).into(),
        );
        app.set_brew_enabled(purge_ready(s) && s.scale_present);
        app.set_brew_direct_enabled(brew_ready(s, c) && s.scale_present);
        app.set_brew_direct_reason(brew_warning(s, c).into());
        app.set_profile_name(c.profile.name.as_str().into());
        app.set_brew_recipe(recipe(&c.profile).into());
        self.guided(app, s, c);
        app.set_minus_enabled(weight.is_some_and(|w| w > min));
        app.set_plus_enabled(weight.is_some_and(|w| w < max));
        app.set_warning(brew_warning(s, c).into());
        app.set_detail(recipe(&c.profile).into());
        app.set_steam(s.steam_active);
        app.set_steam_enabled(steam_ready(s, c));
        if s.steam_active {
            app.set_target(format!("{} °C", degrees(s.steam_target_c)).into());
            app.set_minus_enabled(s.steam_target_c > STEAM_TARGET_MIN_C);
            app.set_plus_enabled(s.steam_target_c < STEAM_TARGET_MAX_C);
            app.set_warning(SharedString::default());
            app.set_detail(
                format!(
                    "sonde {} · fin dans {} min",
                    if s.boiler_temperature_valid {
                        number(s.boiler_sensor_temperature_c, 1, " °C")
                    } else {
                        "-".into()
                    },
                    s.steam_remaining_s.div_ceil(60)
                )
                .into(),
            );
        }
        let rows = c
            .profile
            .phases
            .iter()
            .map(|p| {
                tile(
                    &p.name,
                    setpoint_text(p),
                    &exits_text(p),
                    true,
                    kind_tone(p.kind),
                )
            })
            .collect();
        sync(app.get_phases(), rows, |m| app.set_phases(m));
        app.set_finished(s.cycle_state == CycleState::Finished);
        app.set_close_enabled(!s.capture_cooldown);
        app.set_close_label(if s.capture_cooldown {
            format!(
                "fermer · {} s",
                s.capture_cooldown_remaining_ms.div_ceil(1000)
            )
            .into()
        } else {
            "fermer".into()
        });
        let phase = match s.cycle_state {
            CycleState::ThermalPreheat => "pré-chauffe",
            CycleState::Filling | CycleState::Preinfusion | CycleState::Brew
                if !s.phase_name.is_empty() =>
            {
                s.phase_name.as_str()
            }
            CycleState::Filling | CycleState::Preinfusion => kind_title(s.cycle_state),
            CycleState::Finished if s.capture_cooldown => {
                if s.shot.drip_done {
                    "écoulement"
                } else {
                    "dernières gouttes"
                }
            }
            CycleState::Finished => "terminé",
            _ => "infusion",
        };
        app.set_purge_active(s.cycle_state == CycleState::Purge);
        app.set_phase(if s.cycle_state == CycleState::Purge {
            "purge".into()
        } else {
            phase.into()
        });
        app.set_started(shot_date_text(s.shot_start_unix_s).into());
        app.set_purge_time(
            if s.cycle_state == CycleState::Finished && s.last_shot_available {
                number(s.last_shot_weight_g, 1, " g").into()
            } else if s.cycle_weight_goal && s.cycle_state != CycleState::Purge {
                number(s.weight_g - s.cycle_start_weight_g, 1, " g").into()
            } else {
                number(s.cycle_elapsed_ms as f32 / 1000.0, 0, " s").into()
            },
        );
        app.set_legacy_split(
            s.cycle_weight_goal
                && s.cycle_state != CycleState::Purge
                && s.cycle_state != CycleState::Finished,
        );
        app.set_legacy_time(format!("{} s", s.cycle_elapsed_ms / 1000).into());
        app.set_purge_detail(
            format!(
                "{} · {}",
                number(s.flow_ml_s, 2, " ml/s"),
                number(s.pressure_bar, 1, " bar")
            )
            .into(),
        );
        if s.cycle_state == CycleState::Purge {
            app.set_progress(
                (s.cycle_elapsed_ms as f32 / (c.purge_max_s.max(1) as f32 * 1000.0))
                    .clamp(0.0, 1.0),
            );
        }
        if !s.shot.active && s.cycle_state != CycleState::Idle && s.cycle_state != CycleState::Purge
        {
            let target = weight.unwrap_or(0.0).max(1.0);
            let progress = if s.cycle_state == CycleState::Finished {
                1.0
            } else if s.cycle_state == CycleState::ThermalPreheat {
                s.cycle_elapsed_ms as f32 / (c.brew_preheat_time_s.max(0.1) * 1000.0)
            } else if s.cycle_weight_goal {
                (s.weight_g - s.cycle_start_weight_g) / target
            } else {
                0.0
            };
            app.set_progress(progress.clamp(0.0, 1.0));
        }
        let shot = &s.shot;
        let total = if shot.pump_stopped() {
            shot.pump_stop_s
        } else {
            shot.elapsed_s
        };
        let mut brew_tiles = alloc::vec![
            tile("poids", number(shot.cup_weight_g, 1, " g"), "", true, 0),
            tile(
                "temps infusion",
                number(shot.infusion_s, 1, " s"),
                "",
                true,
                0
            ),
            tile(
                "moyenne en tasse",
                number(shot.cup_mean_c, 1, "°"),
                "",
                true,
                0
            ),
            tile("temps total", number(total, 1, " s"), "", true, 0),
            tile(
                "débit infusion",
                number(shot.infusion_cup_g_s, 2, " g/s"),
                "",
                true,
                0
            ),
            tile(
                "résistance",
                number(shot.resistance_bar_s_g, 1, ""),
                "",
                true,
                0
            )
        ];
        if shot.cup_mean_c.is_finite() {
            brew_tiles[2].detail = format!("cible {:.0}°", c.brew_temperature_c()).into();
        }
        if shot.pump_start_s.is_finite() {
            brew_tiles[3].aside =
                format!("pompe {}", number(total - shot.pump_start_s, 1, "")).into();
        }
        if shot.infusion_ml_s.is_finite() {
            brew_tiles[4].aside = number(shot.infusion_ml_s, 2, " ml/s").into();
        }
        brew_tiles[5].aside = "bar·s/g".into();
        if shot.plateau_pressure_bar.is_finite() {
            brew_tiles[5].detail = number(shot.plateau_pressure_bar, 1, " bar").into();
        }
        sync(app.get_brew_values(), brew_tiles, |m| {
            app.set_brew_values(m)
        });
        let live = alloc::vec![
            tile("chauffe", number(s.heating_power_pct, 0, " %"), "", true, 0),
            tile("pompe", format!("{} %", s.pump_pct), "", true, 0),
            tile(
                "débit balance",
                number(shot.cup_rate_g_s, 2, " g/s"),
                "",
                true,
                0
            ),
            tile("débit pompe", number(s.flow_ml_s, 2, " ml/s"), "", true, 0)
        ];
        sync(app.get_live_values(), live, |m| app.set_live_values(m));
        app.set_reserve_visible(shot.active && !shot.pump_stopped());
        app.set_reserve_x(
            ((shot.axis_s - screen_core::shot_summary::ShotSummaryBuilder::DRIP_RESERVE_S) * 736.0
                / shot.axis_s.max(1.0))
            .clamp(0.0, 734.0),
        );
        let names = [
            ("PRÉ-CHAUFFE", "CHAUF."),
            ("REMPLISSAGE", "REMPL."),
            ("PRÉ-INFUSION", "PRÉ-INF."),
            ("MONTÉE", "MONT."),
            ("INFUSION", "INF."),
            ("GOUTTES", "GOUTT."),
        ];
        let mut segments = Vec::new();
        let scale = 736.0 / shot.axis_s.max(1.0);
        for (i, (name, short)) in names.iter().enumerate() {
            let start = shot.segment_start_s[i];
            let end = shot.segment_end_s[i];
            if !start.is_finite() || !end.is_finite() || end <= start {
                continue;
            }
            let x = (start * scale).clamp(0.0, 734.0);
            let width = ((end * scale).min(736.0) - x - 2.0).max(2.0);
            segments.push(Segment {
                x,
                width,
                name: (*name).into(),
                short: (*short).into(),
                value: if width > 40.0 {
                    if i == 5 {
                        format!("+{}", number(shot.drip_gain_g, 1, " g")).into()
                    } else {
                        number(end - start, 1, "").into()
                    }
                } else {
                    "".into()
                },
                tone: i as i32,
                active: s.cycle_state.is_active() && (end - shot.elapsed_s).abs() < 0.3,
            });
        }
        sync(app.get_segments(), segments, |m| app.set_segments(m));
    }
    #[allow(
        clippy::large_stack_frames,
        reason = "documents Slint et instantanés temporaires, moins de 4 Ko par appel sur une pile d’au moins 16 Ko"
    )]
    fn diagnostics(&self, app: &AppWindow, s: &Snapshot, c: &Config) {
        let measure = |valid: bool, value: String, fresh: Freshness| {
            let state = diag_state(valid, fresh);
            let value = if state == DIAG_ERROR {
                "-".into()
            } else {
                value
            };
            (state, value, diag_detail(state))
        };
        let (pressure, pressure_value, pressure_detail) = measure(
            s.pressure_valid,
            number(s.pressure_bar, 1, " bar"),
            s.pressure_freshness,
        );
        let (boiler, boiler_value, boiler_detail) = measure(
            s.boiler_temperature_valid,
            number(s.boiler_temperature_c, 1, "°"),
            s.boiler_temperature_freshness,
        );
        let (flow, flow_value, flow_detail) = measure(
            s.flow_valid,
            number(s.flow_ml_s, 1, " ml/s"),
            s.flow_freshness,
        );
        let pump = if s.pump_fault || s.pump_dry || !s.sensors_alive {
            DIAG_ERROR
        } else if !s.pump_ready {
            DIAG_WARN
        } else {
            DIAG_VALID
        };
        let pump_detail = if s.pump_dry {
            "à sec"
        } else if s.pump_fault {
            "défaut"
        } else {
            match pump {
                DIAG_VALID => "valide",
                DIAG_WARN => "en défaut",
                _ => "absent",
            }
        };
        let valve = diag_state(s.sensors_alive, s.actuators_freshness);
        let valve_detail = if s.maintenance_valve_open && valve != DIAG_ERROR {
            "maintenance"
        } else {
            diag_detail(valve)
        };
        let heating = if c.heating_enabled {
            diag_state(
                s.sensors_alive && s.heating_power_capable,
                s.heating_freshness,
            )
        } else {
            DIAG_DISABLED
        };
        let can_errors = u64::from(s.sensors_twai_rx_errors)
            + u64::from(s.sensors_twai_tx_errors)
            + u64::from(s.sensors_twai_bus_errors);
        let mut versions = diag_tile(
            "versions",
            if s.sensors_alive {
                DIAG_VALID
            } else {
                DIAG_WARN
            },
            format!(
                "{}.{}.{}",
                s.screen_version_major, s.screen_version_minor, s.screen_version_patch
            ),
            "screen",
        );
        versions.aside = format!(
            "{}.{}.{}",
            s.sensors_version_major, s.sensors_version_minor, s.sensors_version_patch
        )
        .into();
        let tiles = alloc::vec![
            diag_tile("pression", pressure, pressure_value, pressure_detail),
            diag_tile("chaudière", boiler, boiler_value, boiler_detail),
            diag_tile("débit", flow, flow_value, flow_detail),
            diag_tile("pompe", pump, format!("{} %", s.pump_pct), pump_detail),
            diag_tile(
                "vanne",
                valve,
                if s.valve_open { "ouverte" } else { "fermée" }.into(),
                valve_detail
            ),
            diag_tile(
                "chauffage",
                heating,
                if c.heating_enabled {
                    number(s.heating_power_accepted_pct, 1, " %")
                } else {
                    "OFF".into()
                },
                if heating == DIAG_DISABLED {
                    "désactivé"
                } else {
                    diag_detail(heating)
                }
            ),
            diag_tile(
                "bus can",
                if s.sensors_alive {
                    DIAG_VALID
                } else {
                    DIAG_ERROR
                },
                if s.sensors_alive { "OK" } else { "ERREUR" }.into(),
                &error_count(can_errors)
            ),
            diag_tile(
                "balance",
                if s.scale_present {
                    DIAG_VALID
                } else {
                    DIAG_ERROR
                },
                if s.scale_present {
                    number(s.weight_g, 1, " g")
                } else {
                    "-".into()
                },
                match s.scale_source {
                    ScaleSource::Cell => "cellule",
                    ScaleSource::Acaia => "acaia",
                    ScaleSource::None => "absente",
                }
            ),
            versions
        ];
        sync(app.get_diagnostics(), tiles, |m| app.set_diagnostics(m));
        app.set_diag_memory(
            format!(
                "sram libre {} · plus gros bloc {}",
                memory_size(s.internal_heap_free),
                memory_size(s.internal_heap_largest)
            )
            .into(),
        );
        // Écran (SHT40) puis capteurs (TMP102).
        let screen = if s.enclosure_valid {
            format!(
                "{} · {} %",
                number(s.enclosure_temperature_c, 1, " °C"),
                number(s.enclosure_humidity_pct, 0, "")
            )
        } else {
            "-".into()
        };
        let sensors = if s.sensors_enclosure_valid {
            number(s.sensors_enclosure_temperature_c, 1, " °C")
        } else {
            "-".into()
        };
        app.set_enclosure(format!("boîtiers {screen} | {sensors}").into());
        match self.menu {
            4 => {
                app.set_menu_title("vanne · maintenance".into());
                app.set_menu_body(if !s.maintenance_valve_capable {
                    "module capteurs à mettre à jour".into()
                } else if s.maintenance_valve_open {
                    format!(
                        "vanne ouverte · fermeture dans {} s",
                        s.lease_remaining_ms.div_ceil(1000)
                    )
                    .into()
                } else if c.heating_enabled {
                    "désactiver le chauffage avant d'ouvrir".into()
                } else {
                    "vanne fermée · pompe arrêtée".into()
                });
                app.set_menu_hint(
                    "pompe arrêtée · ouvrir la buse vapeur pour laisser entrer l'air".into(),
                );
                app.set_menu_left(
                    if s.maintenance_valve_open {
                        "relancer 30 s"
                    } else {
                        "ouvrir 30 s"
                    }
                    .into(),
                );
                app.set_menu_right("fermer la vanne".into());
                app.set_menu_left_enabled(
                    s.sensors_alive
                        && !s.lockout
                        && s.maintenance_valve_capable
                        && !c.heating_enabled,
                );
                app.set_menu_right_enabled(s.maintenance_valve_open);
                app.set_menu_left_destructive(false);
            }
            5 => {
                app.set_menu_title("chauffage".into());
                app.set_menu_body(
                    if c.heating_enabled {
                        "chauffage actuellement activé"
                    } else {
                        "chauffage actuellement désactivé"
                    }
                    .into(),
                );
                app.set_menu_hint("".into());
                app.set_menu_left("activer".into());
                app.set_menu_right("désactiver".into());
                app.set_menu_left_enabled(!c.heating_enabled);
                app.set_menu_right_enabled(c.heating_enabled);
                app.set_menu_left_destructive(false);
            }
            7 => {
                let cell = s.scale_source == ScaleSource::Cell;
                app.set_menu_title("balance".into());
                app.set_menu_body(
                    if cell {
                        format!("{} · brut {}", number(s.weight_g, 1, " g"), s.scale_raw)
                    } else if s.scale_present {
                        format!("{} · cellule non visible", number(s.weight_g, 1, " g"))
                    } else {
                        "cellule non visible".into()
                    }
                    .into(),
                );
                app.set_menu_hint(
                    if s.scale_calibration.measuring {
                        "mesure…".into()
                    } else {
                        match s.scale_calibration.note {
                            CalibrationNote::Idle if cell => "plateau vide, puis zéro".into(),
                            CalibrationNote::Idle => "la calibration exige la cellule".into(),
                            CalibrationNote::ZeroSaved => {
                                "zéro enregistré · poser 100 g, puis 100 g posés".into()
                            }
                            CalibrationNote::Saved => format!(
                                "{} comptes/g enregistrés",
                                number(s.scale_counts_per_g, 1, "")
                            ),
                            CalibrationNote::MassAbsent => {
                                "masse absente : moins de 10 comptes/g".into()
                            }
                            CalibrationNote::Lost => "mesure annulée : cellule perdue".into(),
                            CalibrationNote::Invalid => {
                                "mesure annulée : conversion invalide".into()
                            }
                            CalibrationNote::CycleActive => "refusé : un cycle est en cours".into(),
                            CalibrationNote::NotCell => "refusé : cellule non visible".into(),
                            CalibrationNote::Busy => "une mesure est déjà en cours".into(),
                            CalibrationNote::StorageFailed => {
                                "enregistrement impossible : valeur perdue au redémarrage".into()
                            }
                        }
                    }
                    .into(),
                );
                app.set_menu_left("zéro (vide)".into());
                app.set_menu_right("100 g posés".into());
                let ready = cell && !s.scale_calibration.measuring;
                app.set_menu_left_enabled(ready);
                app.set_menu_right_enabled(ready);
                app.set_menu_left_destructive(false);
            }
            _ => {}
        }
    }
    #[allow(
        clippy::large_stack_frames,
        reason = "documents Slint et instantanés temporaires, moins de 4 Ko par appel sur une pile d’au moins 16 Ko"
    )]
    fn settings(&self, app: &AppWindow, c: &Config) {
        let mut tiles = Vec::new();
        for &e in &EDITS[self.settings_page] {
            let t = match e {
                0..=4 => tile(NAMES[e], tile_value(c, e), "", true, 0),
                102 => tile("réinitialiser réseau", "effacer".into(), "", true, 2),
                103 => tile("calibrations", "depuis /config".into(), "", false, 0),
                104 => tile("réinitialiser LCD", "redémarrer".into(), "", true, 0),
                105 => tile("veille", "automatique".into(), "", false, 0),
                _ => continue,
            };
            tiles.push(t);
        }
        sync(app.get_settings(), tiles, |m| app.set_settings(m));
        app.set_settings_title(if self.settings_page == 0 {
            "infusion".into()
        } else {
            "machine".into()
        });
        if let Some(e) = self.editor {
            app.set_editor_title(NAMES[e].into());
            app.set_editor_unit(UNITS[e].into());
            app.set_editor_decimal(decimal(e));
            app.set_editor_value(self.editor_value.clone().into());
            app.set_editor_error(self.editor_error.clone().into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ready() -> Snapshot {
        Snapshot {
            sensors_alive: true,
            scale_present: true,
            screen_uptime_s: 5,
            ..Snapshot::default()
        }
    }
    #[test]
    fn groups_stagger_without_catch_up() {
        let mut r = Refresh::default();
        assert_eq!(r.due(0), Some(0));
        assert_eq!(r.due(62_499), None);
        assert_eq!(r.due(62_500), Some(1));
        assert_eq!(r.due(500_000), Some(2));
        assert_eq!(r.due(500_000), None);
        assert_eq!(r.due(562_500), Some(3));
        assert_eq!(r.due(625_000), Some(0));
    }
    fn config_at(temperature_c: f32) -> Config {
        let mut profile = brew::default_profile();
        profile.temperature_c = temperature_c;
        Config {
            profile: alloc::sync::Arc::new(profile),
            ..Config::default()
        }
    }
    #[test]
    fn keypad_replaces_initial_value_and_sends_the_target_weight() {
        let mut p = Presenter::default();
        let s = ready();
        let c = Config::default();
        p.command(5, "", 0, &s, &c);
        assert_eq!(p.editor_value, "20,0");
        p.command(14, ",", 0, &s, &c);
        assert_eq!(p.editor_value, "0,");
        p.command(14, "9", 0, &s, &c);
        assert!(p.command(15, "", 0, &s, &c).is_none());
        assert_eq!(p.editor_error, "valeur hors limites");
        p.command(14, "back", 0, &s, &c);
        p.command(14, "back", 0, &s, &c);
        p.command(14, "back", 0, &s, &c);
        for d in ["3", "2", ",", "5"] {
            p.command(14, d, 0, &s, &c);
        }
        assert_eq!(p.editor_value, "32,5");
        assert_eq!(
            p.command(15, "", 0, &s, &c),
            Some(core_action(Action::SetTargetWeight(32.5)))
        );
        p.feedback(Reply::Action(screen_core::core::ActionResult::of(
            ActionStatus::Ok,
        )));
        assert_eq!(p.page, 0);
    }
    #[test]
    fn target_weight_buttons_step_by_half_a_gram_within_bounds() {
        let mut p = Presenter::default();
        let s = ready();
        let c = Config::default();
        assert_eq!(
            p.command(7, "", 0, &s, &c),
            Some(core_action(Action::SetTargetWeight(20.5)))
        );
        assert_eq!(
            p.command(6, "", 0, &s, &c),
            Some(core_action(Action::SetTargetWeight(19.5)))
        );
        assert_eq!(half_gram(20.25 + 0.5), 21.0);
        assert_eq!(half_gram(20.25 - 0.5), 20.0);
    }
    #[test]
    fn stop_lead_goes_through_its_action_and_refusals_show() {
        let mut p = Presenter::default();
        let s = ready();
        let c = Config::default();
        p.command(13, "1", 0, &s, &c);
        assert_eq!(p.editor_value, "0,5");
        p.command(14, "2", 0, &s, &c);
        assert_eq!(
            p.command(15, "", 0, &s, &c),
            Some(core_action(Action::SetStopLead(2.0)))
        );
        p.feedback(Reply::Action(screen_core::core::ActionResult::of(
            ActionStatus::CycleActive,
        )));
        assert_eq!(
            (p.page, p.editor_error.as_str()),
            (5, "un cycle est en cours")
        );
        p.command(10, "", 0, &s, &c);
        assert_eq!(p.page, 3);
    }
    #[test]
    fn global_settings_use_the_config_path() {
        let mut p = Presenter::default();
        let s = ready();
        let c = Config::default();
        p.command(13, "2", 0, &s, &c);
        for d in ["8", "0"] {
            p.command(14, d, 0, &s, &c);
        }
        let Some(UiRequest::Core(Input::PutConfig(next))) = p.command(15, "", 0, &s, &c) else {
            panic!("le plafond de pompe passe par la configuration");
        };
        assert_eq!(next.brew_pump_max_pct, 80);
        assert_eq!(config::validate(&next), None);
        // Pas de 5 % : 82 est refusé.
        p.command(13, "2", 0, &s, &c);
        for d in ["8", "2"] {
            p.command(14, d, 0, &s, &c);
        }
        assert!(p.command(15, "", 0, &s, &c).is_none());
        assert_eq!(p.editor_error, "valeur hors limites");
    }
    #[test]
    fn integer_overflow_cannot_wrap_to_valid_pump() {
        let mut p = Presenter::default();
        let s = ready();
        let c = Config::default();
        p.settings_page = 0;
        p.command(13, "2", 0, &s, &c);
        for d in ["3", "5", "6"] {
            p.command(14, d, 0, &s, &c);
        }
        assert!(p.command(15, "", 0, &s, &c).is_none());
    }
    #[test]
    fn release_survives_preemption() {
        let mut p = Presenter::default();
        let mut s = ready();
        s.lockout = true;
        assert_eq!(
            p.command(3, "", 0, &s, &Config::default()),
            Some(core_action(Action::PurgeRelease))
        );
        assert!(p.command(1, "", 0, &s, &Config::default()).is_none());
    }
    #[test]
    fn brew_button_opens_the_choice_and_direct_sends_start_brew() {
        let mut p = Presenter::default();
        let mut s = ready();
        s.pump_ready = true;
        let c = Config::default();
        assert!(p.command(21, "", 0, &s, &c).is_none());
        assert!(p.brew_choice);
        assert_eq!(
            p.command(1, "", 0, &s, &c),
            Some(core_action(Action::StartBrew))
        );
        assert!(!p.brew_choice);
        p.command(21, "", 0, &s, &c);
        assert_eq!(
            p.command(22, "", 0, &s, &c),
            Some(core_action(Action::GuidedOpen))
        );
        assert!(!p.brew_choice);
        p.command(21, "", 0, &s, &c);
        assert!(p.command(23, "", 0, &s, &c).is_none());
        assert!(!p.brew_choice);
    }
    #[test]
    fn guided_quit_passes_the_active_cycle_filter() {
        let mut p = Presenter::default();
        let mut s = ready();
        s.cycle_state = CycleState::Purge;
        let c = Config::default();
        assert_eq!(
            p.command(25, "", 0, &s, &c),
            Some(core_action(Action::GuidedQuit))
        );
        assert!(p.command(24, "", 0, &s, &c).is_none());
    }
    #[test]
    fn rinse_threshold_text_follows_the_setpoint() {
        let c = config_at(92.0);
        assert_eq!(
            hint_text(Hint::WaitRinseTemp, Screen::Rinse, &c),
            "attendez 87 °C"
        );
        assert_eq!(
            hint_text(Hint::ConnectScale, Screen::Rinse, &c),
            "connectez la balance"
        );
        assert_eq!(
            hint_text(Hint::ConnectScale, Screen::Wait, &c),
            "reconnectez la balance"
        );
    }
    #[test]
    fn guided_target_shows_the_setpoint_while_waiting() {
        let c = config_at(91.5);
        let mut v = guided::View {
            hint: Hint::WaitSetpoint,
            ..guided::View::default()
        };
        assert_eq!(guided_target(&v, &c), "→ 91,5°");
        v.hint = Hint::WaitBrewTemp;
        assert_eq!(guided_target(&v, &c), "→ 91,5°");
        v.hint = Hint::PressStart;
        assert_eq!(guided_target(&v, &c), "");
    }
    #[test]
    fn recipe_line_drops_missing_dose_and_basket() {
        let mut p = brew::default_profile();
        assert_eq!(recipe(&p), "7,5 g → 20 g · LM1 41 mm · 90 °C");
        p.dose_g = Some(16.5);
        p.basket.clear();
        p.temperature_c = 93.5;
        assert_eq!(recipe(&p), "16,5 g → 20 g · 93,5 °C");
        p.dose_g = None;
        assert_eq!(recipe(&p), "20 g · 93,5 °C");
    }
    #[test]
    fn default_profile_rows_read_like_the_phase_table() {
        let p = brew::default_profile();
        let rows: Vec<(String, String)> = p
            .phases
            .iter()
            .map(|ph| (setpoint_text(ph), exits_text(ph)))
            .collect();
        assert_eq!(rows[0], ("4,5 ml/s".into(), "≥ 0,8 bar · 10 s".into()));
        assert_eq!(rows[1], ("2,8 ml/s · ≤ 2,75 bar".into(), "6 s".into()));
        assert_eq!(
            rows[2],
            (
                "9 ml/s · ≤ 9,0 bar → en 2,5 s".into(),
                "≥ 8,0 bar · 15 s".into()
            )
        );
        assert_eq!(
            rows[3],
            ("9,0 bar · ≤ 9 ml/s".into(), "≥ 20 g · 60 s".into())
        );
    }
    #[test]
    fn rows_cover_off_hold_units_and_operators() {
        use brew::{Curve, Exit, Pump, Transition};
        let mut ph = brew::default_profile().phases[1].clone();
        ph.pump = Pump {
            control: Control::Off,
            pressure_bar: None,
            flow_ml_s: None,
        };
        assert_eq!(setpoint_text(&ph), "pompe arrêtée");
        ph.pump = Pump {
            control: Control::Pressure,
            pressure_bar: Some(Level::Hold),
            flow_ml_s: None,
        };
        ph.transition = Some(Transition {
            curve: Curve::Linear,
            over: Over::Weight,
            length: 3.0,
            from_measured: false,
        });
        assert_eq!(setpoint_text(&ph), "tenue → en 3 g");
        ph.transition.as_mut().unwrap().over = Over::Pumped;
        ph.transition.as_mut().unwrap().length = 0.0;
        assert_eq!(setpoint_text(&ph), "tenue → sur la phase");
        let exit = |measure, op, value| Exit { measure, op, value };
        ph.exits = alloc::vec![
            exit(Measure::Ratio, Op::Gte, 2.7),
            exit(Measure::Pumped, Op::Gte, 12.5),
            exit(Measure::Flow, Op::Lte, 1.0),
        ];
        assert_eq!(exits_text(&ph), "≥ × 2,7 · ≥ 12,5 ml · ≤ 1 ml/s · 6 s");
    }
    #[test]
    fn profile_page_opens_from_the_pill_and_goes_back_home() {
        let mut p = Presenter::default();
        let s = ready();
        let c = Config::default();
        assert!(p.command(26, "", 0, &s, &c).is_none());
        assert_eq!(p.page, 9);
        p.command(10, "", 0, &s, &c);
        assert_eq!(p.page, 0);
    }
    #[test]
    fn brew_needs_a_scale_and_says_why() {
        let mut p = Presenter::default();
        let mut s = ready();
        s.pump_ready = true;
        s.scale_present = false;
        let c = Config::default();
        assert!(p.command(21, "", 0, &s, &c).is_none());
        assert!(!p.brew_choice);
        assert_eq!(brew_warning(&s, &c), "balance absente");
        assert_eq!(refusal_text(ActionStatus::NoScale), "balance absente");
    }
    #[test]
    fn wifi_is_session_input_and_never_navigation() {
        let mut p = Presenter {
            page: 3,
            ..Presenter::default()
        };
        let s = ready();
        assert_eq!(
            p.command(11, "", 0, &s, &Config::default()),
            Some(UiRequest::Core(Input::WifiEnabled(false)))
        );
        assert_eq!(p.page, 3);
    }
    #[test]
    fn active_cycle_only_accepts_stop_and_release() {
        let mut p = Presenter::default();
        let mut s = ready();
        s.cycle_state = CycleState::Brew;
        assert!(p.command(8, "", 0, &s, &Config::default()).is_none());
        assert_eq!(
            p.command(9, "", 0, &s, &Config::default()),
            Some(core_action(Action::StopBrew))
        );
    }
}

#[cfg(test)]
mod clock_tests {
    use super::*;
    #[test]
    fn cet_cest_boundaries_and_optional_clock() {
        assert_eq!(clock_text(None), "");
        let spring = days_from_civil(2026, 3, 29) * 86400 + 3600;
        assert_eq!(clock_text(Some(spring - 60)), "01:59");
        assert_eq!(clock_text(Some(spring)), "03:00");
        let autumn = days_from_civil(2026, 10, 25) * 86400 + 3600;
        assert_eq!(clock_text(Some(autumn - 60)), "02:59");
        assert_eq!(clock_text(Some(autumn)), "02:00");
        assert_eq!(
            shot_date_text(days_from_civil(2026, 12, 31) * 86400 + 23 * 3600),
            "01/01 · 00:00"
        );
    }
}
