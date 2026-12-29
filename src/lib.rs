//! diary_core: pure local rule engine.
//! Boundary: UI shells (Android Kotlin / iOS Swift) call this core via UniFFI.
//! Core owns extraction, rules, and later the data layer. No platform APIs here.

pub mod engine;
pub mod model;
pub mod rules;

pub use engine::{extract, extract_with_rules};
pub use model::{Extraction, KnownMatter, ProposalKind};
pub use rules::RulePack;
