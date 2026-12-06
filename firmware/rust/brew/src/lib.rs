//! Profils d'infusion par phases : types, bornes, validation et codage
//! binaire à taille fixe. Partagé par l'écran (no_std), coffeetool et le
//! simulateur.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod codec;
pub mod engine;
pub mod profile;

pub use codec::{DecodeError, PROFILE_BLOB_LEN, decode, encode};
pub use engine::{Engine, EngineParams, EngineStop, Inputs, Outputs, Regulation};
pub use profile::{
    Control, Curve, Exit, Kind, Level, Measure, Op, Over, Phase, Profile, Pump, Reason, Transition,
    ValidationError, default_profile,
};

/// Pression maximale d'une consigne, d'une limite ou d'une condition : l'OPV
/// s'ouvre vers 10 bar, et au-delà le débitmètre, en amont de la pompe,
/// compterait la recirculation.
pub const OPV_LIMIT_BAR: f32 = 10.0;
