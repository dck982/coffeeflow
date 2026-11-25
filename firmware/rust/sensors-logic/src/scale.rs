//! NAU7802 de la carte scale, sur le bus I2C partagé avec le TMP102 et
//! l'ADS1115 : machine d'état non bloquante.
//!
//! La séquence de mise en route est celle validée au banc
//! (`tests/test_scale_tune_combined.py`), à 40 SPS. Ses attentes (PUR, LDO,
//! fin de CALS, conversions à jeter) sont des états avec échéance sur
//! `now_us` : un `tick` fait quelques transactions I2C au plus et rend la
//! main.
//!
//! CRSD (REG0x11 bit 7) reste à 0, toujours : à 1, le NAU7802 tient SDA bas
//! pour signaler une conversion et bloque le bus partagé.

use crate::machine::Hw;

/// Adresse I2C du NAU7802 (informative : le firmware la connaît).
pub const NAU7802_ADDR: u8 = 0x2A;

const REG_PU_CTRL: u8 = 0x00;
const REG_CTRL1: u8 = 0x01;
const REG_CTRL2: u8 = 0x02;
const REG_ADCO: u8 = 0x12;
/// PGA_PWR : bit 7 = PGA_CAP_EN.
const REG_PGA: u8 = 0x1C;
const REG_I2C_CTRL: u8 = 0x11;
const REG_ADC: u8 = 0x15;
const REG_REVISION: u8 = 0x1F;

const PU_RR: u8 = 0x01;
const PU_PUD: u8 = 0x02;
const PU_PUA: u8 = 0x04;
const PU_PUR: u8 = 0x08;
const PU_CS: u8 = 0x10;
const PU_CR: u8 = 0x20;
const PU_AVDDS: u8 = 0x80;
const CTRL2_CALS: u8 = 0x04;
const CTRL2_CAL_ERR: u8 = 0x08;
/// REG0x02 bits 6:4 CRS = 010 : 40 SPS (fiche NAU7802 Rev 2.6, p. 28).
const CTRL2_CRS_40SPS: u8 = 0x20;
const I2C_WPD: u8 = 0x10;
const I2C_CRSD: u8 = 0x80;
const PGA_CAP_EN: u8 = 0x80;

/// Nouvel essai de mise en route d'un NAU7802 absent ou tombé.
pub const SCALE_RETRY_US: i64 = 5_000 * 1000;
/// Délai après le reset (RR) avant de mettre le NAU7802 en route.
pub const SCALE_RESET_US: i64 = 1000;
pub const SCALE_PUR_TIMEOUT_US: i64 = 100 * 1000;
/// Établissement du LDO et du pont.
pub const SCALE_SETTLE_US: i64 = 600 * 1000;
pub const SCALE_CAL_TIMEOUT_US: i64 = 2000 * 1000;
/// Conversions jetées après l'étalonnage.
pub const SCALE_DISCARD: u8 = 6;
/// 40 SPS = une conversion toutes les 25 ms : CR n'est lu qu'à partir de ce
/// délai après la conversion précédente, pas à chaque passe de la boucle.
pub const SCALE_CONV_MIN_GAP_US: i64 = 20 * 1000;
/// Aucune conversion depuis ce délai : le NAU7802 est tenu pour tombé.
pub const SCALE_CONV_TIMEOUT_US: i64 = 500 * 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaleState {
    /// Absent ou tombé ; nouvel essai à `retry_at_us`.
    Absent {
        retry_at_us: i64,
    },
    /// RR écrit ; PUD à `until_us`.
    Reset {
        until_us: i64,
    },
    /// PUD écrit ; attend PUR.
    PurWait {
        deadline_us: i64,
    },
    /// Configuré ; attend le LDO jusqu'à `until_us`, puis CS et CALS.
    Settle {
        until_us: i64,
    },
    /// CALS lancé ; attend sa fin.
    CalWait {
        deadline_us: i64,
    },
    /// Conversions à jeter encore.
    Discard {
        left: u8,
    },
    Running,
}

/// Une conversion lue : valeur étendue à 32 bits et son numéro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Conversion {
    pub raw: i32,
    pub sequence: u16,
}

pub struct Scale {
    state: ScaleState,
    /// Instant de la dernière conversion lue (ou de la fin de l'étalonnage).
    last_conversion_us: i64,
    sequence: u16,
    pending: Option<Conversion>,
    /// Dernier état journalisé : présent et en conversion.
    present: bool,
    /// Échec d'init déjà journalisé depuis le dernier succès : les essais
    /// suivants, toutes les 5 s, restent muets.
    failure_logged: bool,
}

impl Default for Scale {
    fn default() -> Self {
        Self::new()
    }
}

fn read_reg<H: Hw>(hw: &mut H, reg: u8) -> Option<u8> {
    let mut b = [0u8; 1];
    hw.scale_read(reg, &mut b).then_some(b[0])
}

fn write_reg<H: Hw>(hw: &mut H, reg: u8, value: u8) -> Option<()> {
    hw.scale_write(reg, value).then_some(())
}

impl Scale {
    pub const fn new() -> Self {
        Self {
            state: ScaleState::Absent { retry_at_us: 0 },
            last_conversion_us: 0,
            sequence: 0,
            pending: None,
            present: false,
            failure_logged: false,
        }
    }

    pub fn state(&self) -> ScaleState {
        self.state
    }

    pub fn is_running(&self) -> bool {
        self.state == ScaleState::Running
    }

    /// Numéro de la dernière conversion lue.
    pub fn sequence(&self) -> u16 {
        self.sequence
    }

    /// La conversion lue depuis le dernier appel, en marche seulement.
    pub fn take_conversion(&mut self) -> Option<Conversion> {
        self.pending.take()
    }

    /// Un pas : quelques transactions I2C au plus, jamais d'attente.
    pub fn tick<H: Hw>(&mut self, hw: &mut H) {
        let now = hw.now_us();
        if let Err(reason) = self.step(hw, now) {
            self.fail(now, reason);
        }
    }

    fn fail(&mut self, now: i64, reason: &'static str) {
        if self.present {
            log::warn!("NAU7802 absent : {reason}");
            self.present = false;
            self.failure_logged = true;
        } else if !self.failure_logged {
            log::warn!("NAU7802 : mise en route impossible : {reason}");
            self.failure_logged = true;
        }
        self.pending = None;
        self.state = ScaleState::Absent {
            retry_at_us: now + SCALE_RETRY_US,
        };
    }

    fn step<H: Hw>(&mut self, hw: &mut H, now: i64) -> Result<(), &'static str> {
        const BUS: &str = "erreur I2C";
        match self.state {
            ScaleState::Absent { retry_at_us } => {
                if now >= retry_at_us {
                    write_reg(hw, REG_PU_CTRL, PU_RR).ok_or("pas de réponse")?;
                    self.state = ScaleState::Reset {
                        until_us: now + SCALE_RESET_US,
                    };
                }
            }
            ScaleState::Reset { until_us } => {
                if now >= until_us {
                    write_reg(hw, REG_PU_CTRL, PU_PUD).ok_or(BUS)?;
                    self.state = ScaleState::PurWait {
                        deadline_us: now + SCALE_PUR_TIMEOUT_US,
                    };
                }
            }
            ScaleState::PurWait { deadline_us } => {
                let pu = read_reg(hw, REG_PU_CTRL).ok_or(BUS)?;
                if pu & PU_PUR != 0 {
                    self.configure(hw)?;
                    self.state = ScaleState::Settle {
                        until_us: now + SCALE_SETTLE_US,
                    };
                } else if now >= deadline_us {
                    return Err("PUR jamais levé");
                }
            }
            ScaleState::Settle { until_us } => {
                if now >= until_us {
                    let pu = read_reg(hw, REG_PU_CTRL).ok_or(BUS)?;
                    write_reg(hw, REG_PU_CTRL, pu | PU_CS).ok_or(BUS)?;
                    let c2 = read_reg(hw, REG_CTRL2).ok_or(BUS)?;
                    write_reg(hw, REG_CTRL2, c2 | CTRL2_CALS).ok_or(BUS)?;
                    self.state = ScaleState::CalWait {
                        deadline_us: now + SCALE_CAL_TIMEOUT_US,
                    };
                }
            }
            ScaleState::CalWait { deadline_us } => {
                let c2 = read_reg(hw, REG_CTRL2).ok_or(BUS)?;
                if c2 & CTRL2_CALS == 0 {
                    if c2 & CTRL2_CAL_ERR != 0 {
                        return Err("CAL_ERR");
                    }
                    self.last_conversion_us = now;
                    self.state = ScaleState::Discard {
                        left: SCALE_DISCARD,
                    };
                } else if now >= deadline_us {
                    return Err("étalonnage bloqué");
                }
            }
            ScaleState::Discard { .. } | ScaleState::Running => {
                let since = now - self.last_conversion_us;
                if since >= SCALE_CONV_TIMEOUT_US {
                    return Err("aucune conversion");
                }
                if since < SCALE_CONV_MIN_GAP_US {
                    return Ok(());
                }
                let pu = read_reg(hw, REG_PU_CTRL).ok_or(BUS)?;
                if pu & PU_CR == 0 {
                    return Ok(());
                }
                let mut b = [0u8; 3];
                if !hw.scale_read(REG_ADCO, &mut b) {
                    return Err(BUS);
                }
                // 24 bits signés : le décalage étend le bit 23.
                let raw = i32::from_be_bytes([b[0], b[1], b[2], 0]) >> 8;
                self.last_conversion_us = now;
                self.sequence = self.sequence.wrapping_add(1);
                match self.state {
                    ScaleState::Discard { left } if left > 1 => {
                        self.state = ScaleState::Discard { left: left - 1 };
                    }
                    ScaleState::Discard { .. } => {
                        self.state = ScaleState::Running;
                        self.present = true;
                        self.failure_logged = false;
                        log::info!("NAU7802 présent, en conversion");
                    }
                    _ => {
                        self.pending = Some(Conversion {
                            raw,
                            sequence: self.sequence,
                        });
                    }
                }
            }
        }
        Ok(())
    }

    /// Configuration du banc, à 40 SPS, une fois PUR levé.
    fn configure<H: Hw>(&mut self, hw: &mut H) -> Result<(), &'static str> {
        const BUS: &str = "erreur I2C";
        let rev = read_reg(hw, REG_REVISION).ok_or(BUS)?;
        if rev & 0x0F != 0x0F {
            return Err("révision inattendue");
        }
        let i2c = read_reg(hw, REG_I2C_CTRL).ok_or(BUS)?;
        // WPD = 1, CRSD = 0.
        write_reg(hw, REG_I2C_CTRL, (i2c | I2C_WPD) & !I2C_CRSD).ok_or(BUS)?;
        // VLDO = 001 (4,2 V), gain 128.
        write_reg(hw, REG_CTRL1, 0x0F).ok_or(BUS)?;
        write_reg(hw, REG_CTRL2, CTRL2_CRS_40SPS).ok_or(BUS)?;
        // Horloge du chopper coupée, comme le demande la fiche.
        write_reg(hw, REG_ADC, 0x30).ok_or(BUS)?;
        let pga = read_reg(hw, REG_PGA).ok_or(BUS)?;
        write_reg(hw, REG_PGA, pga | PGA_CAP_EN).ok_or(BUS)?;
        write_reg(hw, REG_PU_CTRL, PU_PUD | PU_PUA | PU_AVDDS).ok_or(BUS)
    }
}
