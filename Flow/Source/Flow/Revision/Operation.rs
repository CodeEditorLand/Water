//! # Flow::Flow::Revision::Operation: revision load, save and comparison
//!
//! Router for the revision operation children; each child owns its contract.

#[path = "Load.rs"]
pub mod Load;

#[path = "Save.rs"]
pub mod Save;

#[path = "Current.rs"]
pub mod Current;

#[path = "Check.rs"]
pub mod Check;

#[path = "Diff.rs"]
pub mod Diff;
