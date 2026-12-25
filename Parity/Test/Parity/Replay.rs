//! # Parity::Test::Parity::Replay: Replay tests

//! ## Contract
//!
//! - Declares `Replay_Classifies_Provider_Outcomes_And_Writes_Shortcuts`,
//!   `Replay_Handles_Native_Miss_And_Ambiguity`,
//!   `Replay_Consults_Generated_Native_Table`,
//!   `Shortcuts_Propose_Pure_Deterministic_Surfaces`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Replay/Replay_Classifies_Provider_Outcomes_And_Writes_Shortcuts.rs"]
pub mod Replay_Classifies_Provider_Outcomes_And_Writes_Shortcuts;

#[path = "Replay/Replay_Handles_Native_Miss_And_Ambiguity.rs"]
pub mod Replay_Handles_Native_Miss_And_Ambiguity;

#[path = "Replay/Replay_Consults_Generated_Native_Table.rs"]
pub mod Replay_Consults_Generated_Native_Table;

#[path = "Replay/Shortcuts_Propose_Pure_Deterministic_Surfaces.rs"]
pub mod Shortcuts_Propose_Pure_Deterministic_Surfaces;
