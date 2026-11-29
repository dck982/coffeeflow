//! Balance à cellule de charge : conversion du brut du NAU7802 en grammes,
//! tare par moyenne et calibration en deux étapes (plateau vide, puis masse
//! connue). Sans horloge ni matériel : le cœur fournit les conversions.
//!
//! Poids = (brut − zéro courant) / comptes par gramme. Le zéro courant vit en
//! RAM et part de `zero_raw` au démarrage ; la tare le déplace sans rien
//! écrire en NVS. Seule la calibration persiste ([`Calibration`]).

use alloc::vec::Vec;

/// Masse posée à la deuxième étape de la calibration.
pub const SCALE_CALIBRATION_MASS_G: f32 = 100.0;
/// Mesuré sur la cellule en place.
pub const DEFAULT_COUNTS_PER_G: f32 = 1850.5;
/// En dessous, la masse n'était pas sur le plateau.
pub const MIN_COUNTS_PER_G: f32 = 10.0;
/// 0,5 s à 40 conversions par seconde.
pub const TARE_SAMPLES: u32 = 20;
/// 2 s à 40 conversions par seconde.
pub const CALIBRATION_SAMPLES: u32 = 80;
/// Le NAU7802 convertit sur 24 bits signés.
const RAW_LIMIT: i32 = 1 << 23;
/// Fenêtre de la moyenne glissante de la goutte : 250 ms à 40 conversions
/// par seconde. Une conversion seule varie de ±0,1 g au repos, autant qu'un
/// seuil de goutte de 0,1 g ; la moyenne de dix en divise l'écart-type par
/// ≈ 3 si le bruit est indépendant d'une conversion à l'autre.
pub const DROP_WINDOW: usize = 10;
/// Fenêtre du poids affiché et lu par la machine (arrêt, débit en tasse) :
/// 100 ms, le pas de la capture. Divise le bruit par ≈ 2 pour ≈ 38 ms de
/// retard, ≈ 0,05 g à 1,4 g/s.
pub const WEIGHT_WINDOW: usize = 4;
/// Borne de l'intervalle de statistiques hors capture, pour que les sommes
/// ne débordent pas quand personne ne les lit.
const INTERVAL_LIMIT: u32 = 4096;

/// Les deux valeurs persistées en NVS, hors du blob de configuration : elles
/// décrivent la cellule montée, pas un réglage de l'utilisateur, et un
/// enregistrement de ce blob sans elles (ancienne NVS) retombe sur les défauts
/// sans migration de schéma.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Calibration {
    /// Brut du plateau vide.
    pub zero_raw: i32,
    pub counts_per_g: f32,
}

impl Default for Calibration {
    fn default() -> Self {
        Self {
            zero_raw: 0,
            counts_per_g: DEFAULT_COUNTS_PER_G,
        }
    }
}

impl Calibration {
    pub const BLOB_LEN: usize = 8;

    /// `zero_raw` puis `counts_per_g`, little-endian.
    pub fn encode(&self) -> Vec<u8> {
        let mut blob = Vec::with_capacity(Self::BLOB_LEN);
        blob.extend_from_slice(&self.zero_raw.to_le_bytes());
        blob.extend_from_slice(&self.counts_per_g.to_le_bytes());
        blob
    }

    /// Un blob absent, de mauvaise taille ou hors limites donne les défauts.
    pub fn decode(blob: Option<&[u8]>) -> Self {
        let Some(blob) = blob.filter(|b| b.len() == Self::BLOB_LEN) else {
            return Self::default();
        };
        let zero_raw = i32::from_le_bytes([blob[0], blob[1], blob[2], blob[3]]);
        let counts_per_g = f32::from_le_bytes([blob[4], blob[5], blob[6], blob[7]]);
        if !counts_per_g.is_finite()
            || counts_per_g < MIN_COUNTS_PER_G
            || !(-RAW_LIMIT..RAW_LIMIT).contains(&zero_raw)
        {
            return Self::default();
        }
        Self {
            zero_raw,
            counts_per_g,
        }
    }
}

/// D'où vient le poids affiché.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScaleSource {
    #[default]
    None,
    /// Cellule de charge, par CAN.
    Cell,
    /// Balance Acaia, par BLE.
    Acaia,
}

impl ScaleSource {
    pub const fn text(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Cell => "cell",
            Self::Acaia => "acaia",
        }
    }
}

/// Étape de calibration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalibrationStep {
    /// Plateau vide.
    Zero,
    /// [`SCALE_CALIBRATION_MASS_G`] posés.
    Mass,
}

/// Dernier résultat de calibration, pour le menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalibrationNote {
    #[default]
    Idle,
    ZeroSaved,
    /// Les comptes par gramme enregistrés sont dans le snapshot.
    Saved,
    /// Moins de [`MIN_COUNTS_PER_G`] : pas de masse sur le plateau.
    MassAbsent,
    /// La cellule a disparu pendant la mesure.
    Lost,
    /// Conversion invalide ou saturée pendant la mesure.
    Invalid,
    /// Cycle d'infusion ou de purge en cours.
    CycleActive,
    /// La cellule n'est pas la source du poids.
    NotCell,
    /// Une mesure est déjà en cours.
    Busy,
    /// Écriture NVS échouée : la valeur ne vaut que jusqu'au redémarrage.
    StorageFailed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CalibrationView {
    pub measuring: bool,
    pub note: CalibrationNote,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    Tare,
    Calibration(CalibrationStep),
}

#[derive(Debug, Clone, Copy)]
struct Average {
    job: Job,
    needed: u32,
    count: u32,
    sum: i64,
}

/// Statistiques des conversions reçues depuis la dernière lecture, en
/// écarts au premier brut de l'intervalle pour garder les sommes petites.
#[derive(Debug, Clone, Copy, Default)]
struct Interval {
    base: i32,
    count: u32,
    sum: i64,
    sum_sq: i64,
}

/// Moyenne, écart-type et nombre des conversions d'un intervalle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IntervalStats {
    pub mean_g: f32,
    /// Écart-type de population, en grammes.
    pub std_g: f32,
    pub conversions: u32,
}

#[derive(Debug, Clone)]
pub struct CellScale {
    saved: Calibration,
    zero_current: i32,
    raw: i32,
    last_sequence: Option<u16>,
    average: Option<Average>,
    note: CalibrationNote,
    /// Dernières conversions valides, la plus ancienne écrasée.
    recent: [i32; DROP_WINDOW],
    recent_len: usize,
    recent_next: usize,
    interval: Interval,
}

impl CellScale {
    pub fn new(saved: Calibration) -> Self {
        Self {
            saved,
            zero_current: saved.zero_raw,
            raw: 0,
            last_sequence: None,
            average: None,
            note: CalibrationNote::Idle,
            recent: [0; DROP_WINDOW],
            recent_len: 0,
            recent_next: 0,
            interval: Interval::default(),
        }
    }

    pub fn saved(&self) -> Calibration {
        self.saved
    }

    pub fn raw(&self) -> i32 {
        self.raw
    }

    pub fn zero_current(&self) -> i32 {
        self.zero_current
    }

    pub fn counts_per_g(&self) -> f32 {
        self.saved.counts_per_g
    }

    pub fn weight_g(&self) -> f32 {
        (self.raw - self.zero_current) as f32 / self.saved.counts_per_g
    }

    /// Poids moyen des [`DROP_WINDOW`] dernières conversions valides, ou de
    /// celles reçues depuis la dernière conversion invalide s'il y en a
    /// moins ; `None` sans aucune.
    pub fn drop_weight_g(&self) -> Option<f32> {
        self.mean_g(DROP_WINDOW)
    }

    /// Poids moyen des [`WEIGHT_WINDOW`] dernières conversions valides, ou
    /// la dernière conversion quand la fenêtre est vide.
    pub fn smoothed_weight_g(&self) -> f32 {
        self.mean_g(WEIGHT_WINDOW)
            .unwrap_or_else(|| self.weight_g())
    }

    /// Moyenne des `n` dernières conversions valides au plus.
    fn mean_g(&self, n: usize) -> Option<f32> {
        let n = n.min(self.recent_len);
        if n == 0 {
            return None;
        }
        let sum: i64 = (1..=n)
            .map(|k| self.recent[(self.recent_next + DROP_WINDOW - k) % DROP_WINDOW])
            .map(|raw| i64::from(raw - self.zero_current))
            .sum();
        Some(sum as f32 / n as f32 / self.saved.counts_per_g)
    }

    /// Statistiques des conversions valides reçues depuis l'appel précédent,
    /// puis remise à zéro ; `None` sans aucune.
    pub fn take_interval(&mut self) -> Option<IntervalStats> {
        let i = core::mem::take(&mut self.interval);
        if i.count == 0 {
            return None;
        }
        let n = i.count as f64;
        let mean = i.sum as f64 / n;
        let variance = (i.sum_sq as f64 / n - mean * mean).max(0.0);
        let counts_per_g = f64::from(self.saved.counts_per_g);
        Some(IntervalStats {
            mean_g: ((f64::from(i.base - self.zero_current) + mean) / counts_per_g) as f32,
            std_g: (libm::sqrt(variance) / counts_per_g) as f32,
            conversions: i.count,
        })
    }

    fn record(&mut self, raw: i32) {
        self.recent[self.recent_next] = raw;
        self.recent_next = (self.recent_next + 1) % DROP_WINDOW;
        self.recent_len = (self.recent_len + 1).min(DROP_WINDOW);
        if self.interval.count >= INTERVAL_LIMIT {
            self.interval = Interval::default();
        }
        if self.interval.count == 0 {
            self.interval.base = raw;
        }
        let d = i64::from(raw - self.interval.base);
        self.interval.count += 1;
        self.interval.sum += d;
        self.interval.sum_sq += d * d;
    }

    /// Une conversion invalide ou saturée vide la fenêtre : la moyenne ne
    /// mêle pas des conversions séparées par un trou.
    fn forget_recent(&mut self) {
        self.recent_len = 0;
        self.recent_next = 0;
    }

    pub fn measuring(&self) -> bool {
        self.average.is_some()
    }

    pub fn view(&self) -> CalibrationView {
        CalibrationView {
            measuring: self.measuring(),
            note: self.note,
        }
    }

    pub fn set_note(&mut self, note: CalibrationNote) {
        self.note = note;
    }

    /// Lance une moyenne. Une tare en cours repart de zéro ; toute autre
    /// mesure en cours refuse.
    pub fn begin(&mut self, job: Job) -> bool {
        if let Some(running) = self.average
            && !(running.job == Job::Tare && job == Job::Tare)
        {
            return false;
        }
        self.average = Some(Average {
            job,
            needed: if job == Job::Tare {
                TARE_SAMPLES
            } else {
                CALIBRATION_SAMPLES
            },
            count: 0,
            sum: 0,
        });
        if job != Job::Tare {
            self.note = CalibrationNote::Idle;
        }
        true
    }

    /// La cellule n'est plus la source : une calibration est annulée avec un
    /// message, une tare simplement abandonnée.
    pub fn cancel_lost(&mut self) {
        if let Some(average) = self.average.take()
            && average.job != Job::Tare
        {
            self.note = CalibrationNote::Lost;
        }
    }

    /// Une conversion. `valid` : NAU en conversion ; `saturated` : brut au
    /// bout de l'échelle. Rend la calibration à écrire en NVS quand une
    /// étape vient de se terminer.
    pub fn on_sample(
        &mut self,
        raw: i32,
        sequence: u16,
        valid: bool,
        saturated: bool,
    ) -> Option<Calibration> {
        // Une trame répétée ne compte pas pour deux conversions.
        if self.last_sequence.replace(sequence) == Some(sequence) {
            return None;
        }
        if !valid {
            self.forget_recent();
            self.cancel_invalid();
            return None;
        }
        self.raw = raw;
        if saturated {
            self.forget_recent();
            self.cancel_invalid();
            return None;
        }
        self.record(raw);
        let average = self.average.as_mut()?;
        average.sum += i64::from(raw);
        average.count += 1;
        if average.count < average.needed {
            return None;
        }
        let Average {
            job, count, sum, ..
        } = self.average.take()?;
        let count = i64::from(count);
        // Moyenne arrondie au plus proche.
        let mean = ((sum * 2 + count * sum.signum()) / (2 * count)) as i32;
        match job {
            Job::Tare => {
                self.zero_current = mean;
                None
            }
            Job::Calibration(CalibrationStep::Zero) => {
                self.zero_current = mean;
                self.saved.zero_raw = mean;
                self.note = CalibrationNote::ZeroSaved;
                Some(self.saved)
            }
            Job::Calibration(CalibrationStep::Mass) => {
                let counts = (mean - self.saved.zero_raw) as f32 / SCALE_CALIBRATION_MASS_G;
                if counts < MIN_COUNTS_PER_G {
                    self.note = CalibrationNote::MassAbsent;
                    return None;
                }
                self.saved.counts_per_g = counts;
                self.note = CalibrationNote::Saved;
                Some(self.saved)
            }
        }
    }

    /// Une conversion invalide interrompt la mesure ; la tare s'abandonne
    /// sans message, comme avec la perte de la cellule.
    fn cancel_invalid(&mut self) {
        if let Some(average) = self.average.take()
            && average.job != Job::Tare
        {
            self.note = CalibrationNote::Invalid;
        }
    }
}
