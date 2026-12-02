//! Pompe à engrenage MPB015 : conversion consigne vers rapport cyclique, et
//! tachymètre.
//!
//! La consigne de la pompe est une tension, produite par un filtre RC
//! derrière la sortie de l'isolateur, qui bascule entre le vert et le jaune
//! de la pompe. Charge et décharge passent par la même résistance : la
//! tension est linéaire en rapport cyclique.

/// Résolution du LEDC de l'ESP32-S3 pour la consigne (il s'arrête à 14 bits).
pub const PUMP_DUTY_BITS: u32 = 14;
/// Rapport cyclique de 100 % : sortie toujours haute. Le LEDC d'esp-hal
/// accepte 0..=2^bits ; 0 est une sortie toujours basse, donc 0 V exact.
pub const PUMP_DUTY_FULL: u16 = 1 << PUMP_DUTY_BITS;

/// Vitesse que `pump_pct` = 100 % demande. À 0,36 ml/tour, 2 500 tr/min
/// déplacent 15 ml/s : de quoi remplir vite et tenir un turbo shot, alors
/// que l'espresso à 9 bar demande ≈ 1 250 tr/min (2 ml/s livrés). La pompe
/// irait jusqu'à 4 500 tr/min ; borner l'échelle à 2 500 donne 1 % =
/// 25 tr/min = 0,15 ml/s.
pub const PUMP_MAX_RPM: u16 = 2500;
/// Vitesse visée par pour cent de `pump_pct`, linéaire.
pub const PUMP_RPM_PER_PCT: u16 = 25;
/// Pente de la vitesse en tr/min par volt de consigne, et vitesse qui manque
/// à l'origine : à sortie libre, la MPB015 tourne à 1 055 × V − 37 tr/min.
/// Droite ajustée au banc le 1/12/2026 (carte combined v3, consignes
/// calculées avec [`PUMP_VMAX_V`]) sur cinq points de 0,49 à 2 V, à moins de
/// 18 tr/min. Sous 0,49 V, la pompe tourne plus vite que la droite et ne
/// descend pas sous ≈ 215 tr/min.
pub const PUMP_RPM_PER_VOLT: f32 = 1055.0;
pub const PUMP_RPM_OFFSET: f32 = 37.0;
/// Consigne au rapport cyclique plein : les 4,98 V du fil jaune de la pompe,
/// × 176 / (176 + 4,4) parce que les 176 kΩ d'entrée de la pompe chargent
/// les 4,4 kΩ du filtre. Les écarts du fil jaune sont absorbés par la droite
/// de [`PUMP_RPM_PER_VOLT`], ajustée avec cette valeur : les deux vont
/// ensemble.
pub const PUMP_VMAX_V: f32 = 4.86;
/// Consigne minimale dès que la pompe doit tourner. Au banc, la MPB015
/// démarre depuis l'arrêt à 0,16 et 0,18 V, pas à 0,12 V ; lancée, elle
/// coupe entre 0,12 et 0,10 V. Sous ce plancher, elle tient ≈ 215 tr/min.
pub const PUMP_MIN_START_V: f32 = 0.18;
/// Vitesse que le contrôleur de la pompe perd par bar au refoulement, à
/// consigne égale. Au banc contre l'OPV, la MPB015 perd 192 tr/min à
/// 1,9 bar, 434 à 5 bar, 673 à 8,3 bar et ≈ 700 vers 9 bar, quelle que soit
/// la vitesse : ≈ 80 tr/min par bar. La consigne les ajoute pour que la
/// vitesse visée soit celle de la pompe en charge. La boucle ainsi formée
/// reste stable : 80 tr/min par bar rendent 0,48 ml/s par bar, moins que ce
/// que la fuite interne seule reprend (≥ 0,58 ml/s par bar jusqu'à 9 bar).
pub const PUMP_RPM_PER_BAR: f32 = 80.0;
/// Pression au-delà de laquelle la compensation ne croît plus : l'OPV
/// s'ouvre avant 10 bar.
pub const PUMP_COMPENSATION_MAX_BAR: f32 = 12.0;

/// Vitesse visée pour `pump_pct` (0 à 100, plafonné), en tr/min.
pub const fn pump_target_rpm(pump_pct: u8) -> u16 {
    let pct = if pump_pct > 100 { 100 } else { pump_pct };
    pct as u16 * PUMP_RPM_PER_PCT
}

/// Rapport cyclique LEDC (14 bits) qui donne la vitesse visée pour
/// `pump_pct` sous `pressure_bar` au refoulement. 0 % donne exactement 0 ;
/// sinon la consigne ne descend pas sous [`PUMP_MIN_START_V`]. Une pression
/// négative ou absente (0) ne retire rien.
pub fn pump_duty(pump_pct: u8, pressure_bar: f32) -> u16 {
    let rpm = pump_target_rpm(pump_pct);
    if rpm == 0 {
        return 0;
    }
    let load_rpm = pressure_bar.clamp(0.0, PUMP_COMPENSATION_MAX_BAR) * PUMP_RPM_PER_BAR;
    let volts = (f32::from(rpm) + load_rpm + PUMP_RPM_OFFSET) / PUMP_RPM_PER_VOLT;
    duty_for_fraction(volts.max(PUMP_MIN_START_V) / PUMP_VMAX_V)
}

/// Rapport cyclique pour une fraction de la consigne au rapport plein.
fn duty_for_fraction(fraction: f32) -> u16 {
    if fraction <= 0.0 {
        return 0;
    }
    if fraction >= 1.0 {
        return PUMP_DUTY_FULL;
    }
    let duty = (fraction * f32::from(PUMP_DUTY_FULL) + 0.5) as u16;
    duty.min(PUMP_DUTY_FULL)
}

/// Écart minimal entre deux fronts du tachymètre : 5 000 tr/min donnent 6 ms
/// entre impulsions, ce qui est plus rapide que tout front réel.
pub const MIN_TACH_EDGE_INTERVAL_US: i64 = 3_000;
/// Sans front depuis ce délai, la pompe est arrêtée (sous 150 tr/min), et
/// une période plus longue n'en est pas une.
pub const TACH_STOPPED_AFTER_US: i64 = 200_000;
/// Un front plus proche du précédent que cette fraction de tour, en
/// millièmes, est un parasite. Les fronts parasites tombent au front opposé
/// du signal, au quart de tour ; les vrais sont à un demi-tour, ou à 35 %
/// d'un tour pour des demi-tours inégaux de 35 / 65.
pub const TACH_MIN_TURN_PERMILLE: u64 = 350;

/// Tachymètre de la pompe, alimenté par l'interruption du front descendant :
/// 2 impulsions par tour.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TachCounter {
    /// Cumulé depuis le démarrage, avec bouclage.
    pub pulse_count: u32,
    /// 0 tant qu'aucun front n'a été accepté.
    pub last_edge_us: i64,
    /// Dernière période entre deux fronts, 0 si inconnue.
    pub period_us: u32,
    /// Période d'avant, 0 si inconnue.
    pub prev_period_us: u32,
    /// Durée d'un tour à la vitesse visée par la consigne, 0 sans consigne.
    pub target_turn_us: u32,
}

impl TachCounter {
    pub const fn new() -> Self {
        Self {
            pulse_count: 0,
            last_edge_us: 0,
            period_us: 0,
            prev_period_us: 0,
            target_turn_us: 0,
        }
    }

    /// Vitesse visée par la consigne, 0 à l'arrêt. Elle borne la durée de
    /// tour de référence du filtre : une période mesurée trop longue (un
    /// vrai front rejeté pendant une accélération) ne peut pas le bloquer à
    /// un front sur deux.
    pub fn set_target_rpm(&mut self, rpm: u16) {
        self.target_turn_us = if rpm == 0 {
            0
        } else {
            60_000_000 / u32::from(rpm)
        };
    }

    /// Durée de tour de référence du filtre : la plus courte de la
    /// mesure et de la consigne, 0 si aucune n'est connue.
    fn reference_turn_us(&self) -> u64 {
        let measured = match (self.period_us, self.prev_period_us) {
            (0, _) => 0,
            (p, 0) => 2 * u64::from(p),
            (p, q) => u64::from(p) + u64::from(q),
        };
        let target = u64::from(self.target_turn_us);
        match (measured, target) {
            (0, t) => t,
            (m, 0) => m,
            (m, t) => m.min(t),
        }
    }

    /// Front descendant à `edge_us`. `true` s'il est compté.
    pub fn on_edge(&mut self, edge_us: i64) -> bool {
        if self.last_edge_us != 0 {
            let period = edge_us - self.last_edge_us;
            if period < MIN_TACH_EDGE_INTERVAL_US {
                return false;
            }
            if period <= TACH_STOPPED_AFTER_US
                && (period as u64) * 1000 < self.reference_turn_us() * TACH_MIN_TURN_PERMILLE
            {
                return false;
            }
            if period > TACH_STOPPED_AFTER_US {
                // La pompe était arrêtée : cette durée n'est pas une période.
                self.period_us = 0;
                self.prev_period_us = 0;
            } else {
                self.prev_period_us = self.period_us;
                self.period_us = period as u32;
            }
        }
        self.pulse_count = self.pulse_count.wrapping_add(1);
        self.last_edge_us = edge_us;
        true
    }

    /// `true` si un front a été accepté depuis le démarrage.
    pub const fn seen(&self) -> bool {
        self.last_edge_us != 0
    }

    /// Vitesse en tr/min à `now_us`. Sur deux périodes (un tour), la somme
    /// moyenne l'écart entre les deux impulsions du tour ; sur une seule,
    /// elle donne un demi-tour. 0 sans front depuis 200 ms.
    pub fn rpm(&self, now_us: i64) -> u16 {
        if self.last_edge_us == 0 || now_us - self.last_edge_us > TACH_STOPPED_AFTER_US {
            return 0;
        }
        let rpm = if self.period_us > 0 && self.prev_period_us > 0 {
            60_000_000 / (u64::from(self.period_us) + u64::from(self.prev_period_us))
        } else if self.period_us > 0 {
            30_000_000 / u64::from(self.period_us)
        } else {
            0
        };
        rpm.min(u64::from(u16::MAX)) as u16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_rpm_is_linear_and_capped() {
        assert_eq!(pump_target_rpm(0), 0);
        assert_eq!(pump_target_rpm(20), 500);
        assert_eq!(pump_target_rpm(100), PUMP_MAX_RPM);
        assert_eq!(pump_target_rpm(200), PUMP_MAX_RPM);
    }

    #[test]
    fn zero_percent_is_exactly_zero_duty() {
        assert_eq!(pump_duty(0, 0.0), 0);
        assert_eq!(pump_duty(0, 9.0), 0);
    }

    #[test]
    fn duty_never_decreases_and_stays_below_full() {
        let mut previous = 0;
        for pct in 1..=100 {
            let duty = pump_duty(pct, 0.0);
            assert!(duty >= previous, "{pct} % : {duty} après {previous}");
            previous = duty;
        }
        assert!(pump_duty(100, PUMP_COMPENSATION_MAX_BAR) < PUMP_DUTY_FULL);
    }

    #[test]
    fn low_setpoints_start_the_pump() {
        // 0,18 V sur 4,86 V : 0,037037 × 16 384 = 607 pas.
        for pct in 1..=6 {
            let duty = pump_duty(pct, 0.0);
            assert!((606..=608).contains(&duty), "{pct} % : {duty}");
        }
        assert!(pump_duty(7, 0.0) > 608);
    }

    #[test]
    fn hand_checked_points() {
        // 100 % : (2 500 + 37) / 1 055 = 2,4047 V sur 4,86 V, soit
        // 0,49480 × 16 384 = 8 107 pas.
        let duty = pump_duty(100, 0.0);
        assert!((8_106..=8_108).contains(&duty), "{duty}");
        // 50 % à 9 bar : (1 250 + 720 + 37) / 1 055 = 1,9024 V, 0,39143 ×
        // 16 384 = 6 413.
        let duty = pump_duty(50, 9.0);
        assert!((6_412..=6_414).contains(&duty), "{duty}");
        // 20 % : (500 + 37) / 1 055 = 0,5090 V, 0,10473 × 16 384 = 1 716.
        let duty = pump_duty(20, 0.0);
        assert!((1_715..=1_717).contains(&duty), "{duty}");
    }

    #[test]
    fn pressure_compensation_is_clamped() {
        assert_eq!(pump_duty(40, -1.0), pump_duty(40, 0.0));
        assert_eq!(
            pump_duty(40, 20.0),
            pump_duty(40, PUMP_COMPENSATION_MAX_BAR)
        );
        assert!(pump_duty(40, 9.0) > pump_duty(40, 5.0));
    }

    #[test]
    fn fraction_at_or_above_one_is_full() {
        assert_eq!(duty_for_fraction(1.0), PUMP_DUTY_FULL);
        assert_eq!(duty_for_fraction(1.5), PUMP_DUTY_FULL);
        assert_eq!(duty_for_fraction(-0.5), 0);
    }

    /// Fronts réguliers à `period_us`, le premier à `start_us`.
    fn feed(tach: &mut TachCounter, start_us: i64, period_us: i64, count: i64) -> i64 {
        let mut t = start_us;
        for _ in 0..count {
            assert!(tach.on_edge(t));
            t += period_us;
        }
        t - period_us
    }

    #[test]
    fn no_edge_means_zero_rpm() {
        let tach = TachCounter::new();
        assert_eq!(tach.rpm(5_000_000), 0);
        assert!(!tach.seen());
    }

    #[test]
    fn rpm_from_regular_edges() {
        // 4 500 tr/min : 2 impulsions par tour, 6 667 µs entre deux.
        let mut tach = TachCounter::new();
        let last = feed(&mut tach, 1_000_000, 6_667, 10);
        let rpm = tach.rpm(last + 1_000);
        assert!((4_499..=4_501).contains(&rpm), "{rpm}");
        assert_eq!(tach.pulse_count, 10);
        assert!(tach.seen());
    }

    #[test]
    fn unequal_halves_average_over_one_turn() {
        // Demi-tours de 12 et 18 ms : un tour dure 30 ms, 2 000 tr/min.
        let mut tach = TachCounter::new();
        tach.on_edge(1_000_000);
        tach.on_edge(1_012_000);
        tach.on_edge(1_030_000);
        assert_eq!(tach.rpm(1_031_000), 2_000);
        tach.on_edge(1_042_000);
        assert_eq!(tach.rpm(1_043_000), 2_000);
    }

    #[test]
    fn single_period_counts_half_a_turn() {
        let mut tach = TachCounter::new();
        tach.on_edge(1_000_000);
        assert_eq!(tach.rpm(1_001_000), 0);
        tach.on_edge(1_020_000);
        // 20 ms par demi-tour : 1 500 tr/min.
        assert_eq!(tach.rpm(1_021_000), 1_500);
    }

    #[test]
    fn bounces_within_3_ms_are_rejected() {
        let mut tach = TachCounter::new();
        assert!(tach.on_edge(1_000_000));
        assert!(!tach.on_edge(1_002_999));
        assert!(tach.on_edge(1_003_000));
        assert_eq!(tach.pulse_count, 2);
        assert_eq!(tach.last_edge_us, 1_003_000);
    }

    #[test]
    fn speed_drops_to_zero_after_200_ms_without_edge() {
        let mut tach = TachCounter::new();
        let last = feed(&mut tach, 1_000_000, 10_000, 5);
        assert_ne!(tach.rpm(last + 200_000), 0);
        assert_eq!(tach.rpm(last + 200_001), 0);
    }

    #[test]
    fn restart_after_a_stop_forgets_the_old_periods() {
        let mut tach = TachCounter::new();
        let last = feed(&mut tach, 1_000_000, 10_000, 5);
        // Arrêt d'une seconde, puis un seul front : pas de période valide.
        tach.on_edge(last + 1_000_000);
        assert_eq!((tach.period_us, tach.prev_period_us), (0, 0));
        assert_eq!(tach.rpm(last + 1_001_000), 0);
        tach.on_edge(last + 1_010_000);
        assert_eq!(tach.rpm(last + 1_011_000), 3_000);
    }

    #[test]
    fn edge_at_a_quarter_turn_is_rejected() {
        // 4 605 tr/min, demi-tour de 6 515 µs : un parasite au front opposé,
        // 3 260 µs après un vrai front, comme dans la purge du 13/11.
        let mut tach = TachCounter::new();
        tach.set_target_rpm(4_500);
        let last = feed(&mut tach, 1_000_000, 6_515, 10);
        assert!(!tach.on_edge(last + 3_260));
        assert!(tach.on_edge(last + 6_515));
        assert_eq!(tach.pulse_count, 11);
        let rpm = tach.rpm(last + 7_000);
        assert!((4_600..=4_610).contains(&rpm), "{rpm}");
    }

    #[test]
    fn quarter_turn_glitch_is_rejected_without_a_target() {
        // Ralentissement après la consigne à 0 : seule la mesure sert.
        let mut tach = TachCounter::new();
        let last = feed(&mut tach, 1_000_000, 10_000, 5);
        assert!(!tach.on_edge(last + 5_000));
        assert!(tach.on_edge(last + 11_000));
    }

    #[test]
    fn unequal_halves_of_35_65_are_kept() {
        let mut tach = TachCounter::new();
        tach.set_target_rpm(2_000);
        let mut t = 1_000_000;
        for _ in 0..10 {
            assert!(tach.on_edge(t));
            t += 10_500;
            assert!(tach.on_edge(t));
            t += 19_500;
        }
        assert_eq!(tach.pulse_count, 20);
    }

    #[test]
    fn a_fast_start_is_followed_up_to_the_target() {
        // Démarrage où chaque demi-tour raccourcit de moitié : la consigne
        // borne la référence, aucun vrai front n'est perdu.
        let mut tach = TachCounter::new();
        tach.set_target_rpm(4_500);
        let mut t = 1_000_000;
        let mut period = 80_000;
        assert!(tach.on_edge(t));
        while period > 6_667 {
            t += period;
            assert!(tach.on_edge(t), "période {period}");
            period /= 2;
        }
        let last = feed(&mut tach, t + 6_667, 6_667, 5);
        assert!((4_499..=4_501).contains(&tach.rpm(last + 100)));
    }

    #[test]
    fn a_rejected_real_edge_does_not_lock_at_half_rate() {
        // Une période mesurée deux fois trop longue (front perdu) : la
        // consigne ramène la référence, le front suivant passe.
        let mut tach = TachCounter::new();
        tach.set_target_rpm(3_000);
        tach.on_edge(1_000_000);
        tach.on_edge(1_020_000);
        tach.on_edge(1_040_000);
        // 20 000 µs mesurés, 10 000 µs visés.
        let mut t = 1_040_000;
        for _ in 0..5 {
            t += 10_000;
            assert!(tach.on_edge(t));
        }
    }

    #[test]
    fn pulse_count_wraps() {
        let mut tach = TachCounter {
            pulse_count: u32::MAX,
            ..TachCounter::new()
        };
        assert!(tach.on_edge(5));
        assert_eq!(tach.pulse_count, 0);
    }
}
