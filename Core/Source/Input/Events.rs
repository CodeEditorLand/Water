//! # Core::Input::Events: events document readers
//!
//! ## Contract
//!
//! - `Events::Fn(<WaterDir>) -> Result<PathBuf, String>`: resolves
//!   `<WaterDir>/Harness/Events.json` when present, else
//!   `<WaterDir>/Events.json`.
//! - `Rows::Fn(<Path>, <Value>) -> Result<Vec<Value>, String>`: extracts event
//!   rows from a plain array, an object with `events`/`Events`, or an object
//!   with `drained[].events` when the flat key is absent.
//! - `Targets::Fn(<Value>) -> Vec<String>`: sorted, deduplicated non-empty
//!   target URLs from `targets`, else `drained[].target`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Events;

pub mod Rows;

pub mod Targets;
