//! # Core::Input: shared Water input readers
//!
//! ## Contract
//!
//! - `Schema::Fn(<WaterDir>) -> Result<Model, String>`: reads
//!   `<WaterDir>/Schema.json` into the typed schema model.
//! - `Dictionary::Fn(<WaterDir>) -> Result<BTreeSet<String>, String>`: reads
//!   `<WaterDir>/Dictionary.json` `surfaces` into exact deduplicated names,
//!   refusing a missing, malformed or empty dictionary (`Dictionary_Missing`).
//! - `Events::Fn(<WaterDir>) -> Result<PathBuf, String>`: resolves
//!   `<WaterDir>/Harness/Events.json` when present, else
//!   `<WaterDir>/Events.json`, refusing both absent with `Events_Missing`.
//! - `Rows::Fn(<Path>, <Value>) -> Result<Vec<Value>, String>`: extracts event
//!   rows from the drained shape (`{events, drained, targets}`), a plain array,
//!   or `drained[].events` when the flat `events` key is absent.
//! - `Targets::Fn(<Value>) -> Vec<String>`: sorted, deduplicated non-empty
//!   target URLs from `targets`, else `drained[].target`.
//! - `MUST` keep the error strings identical across Reverse, Parity and
//!   Coverage so their ledgers and receipts do not change.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Schema`, `Dictionary`, `Events`
//!   and `Rows` own the readers.
//! - `Schema::Fn` does not check `is_file`; callers that need a distinct
//!   `Schema_Missing` refusal check presence themselves.

/// Reads `<WaterDir>/Schema.json` into the typed schema model.
pub mod Schema;

/// Reads `<WaterDir>/Dictionary.json` `surfaces` into exact deduplicated names.
pub mod Dictionary;

/// Resolves the events file path.
pub mod Events;

/// Extracts event rows from a parsed events document.
pub mod Rows;

/// Sorted, deduplicated target URLs from an events document.
pub mod Targets;
