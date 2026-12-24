//! # Parity::Test::Parity::Replay: Replay tests

//! ## Contract
//!
//! - Declares `Replay_Classifies_Provider_Outcomes_And_Writes_Shortcuts`, `Replay_Handles_Native_Miss_And_Ambiguity`, `Replay_Consults_Generated_Native_Table`, `Shortcuts_Propose_Pure_Deterministic_Surfaces`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Replay_Classifies_Provider_Outcomes_And_Writes_Shortcuts;
pub mod Replay_Handles_Native_Miss_And_Ambiguity;
pub mod Replay_Consults_Generated_Native_Table;
pub mod Shortcuts_Propose_Pure_Deterministic_Surfaces;
