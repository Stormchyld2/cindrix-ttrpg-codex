//! Deterministic rules engine. Contains no game rules of its own and never calls an AI.

pub mod dice;
pub mod distribution;
pub mod enforcement;
pub mod engine;
pub mod formula;
pub mod spec;

pub use dice::Dice;
pub use engine::Engine;

/// Recorded with every run: results are only comparable between identical versions.
pub const ENGINE_VERSION: &str = concat!("devlab-mechanics ", env!("CARGO_PKG_VERSION"));
