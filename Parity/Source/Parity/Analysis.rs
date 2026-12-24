//! # Parity::Parity::Analysis: parity classification and Native shortcut proposals
//!
//! Router for the classification, classify, expected-flow, record and shortcut
//! children; each child owns its contract.

#[path = "Classification.rs"]
pub mod Classification;

#[path = "Classify.rs"]
pub mod Classify;

#[path = "Expected_Flow.rs"]
pub mod Expected_Flow;

#[path = "Record.rs"]
pub mod Record;

#[path = "Shortcuts.rs"]
pub mod Shortcuts;
