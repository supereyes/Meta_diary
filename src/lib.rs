//! diary_core: pure local rule engine.
//! Boundary: UI shells (Android Kotlin / iOS Swift) call this core via UniFFI.
//! Core owns extraction, rules, and later the data layer. No platform APIs here.

pub mod engine;
pub mod model;

pub use engine::extract;
pub use model::{Extraction, KnownMatter, ProposalKind};
