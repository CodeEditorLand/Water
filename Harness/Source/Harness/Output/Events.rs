//! # Harness::Harness::Output::Events: the returned events JSON and ledger merge
//!
//! ## Contract
//!
//! - `Fn::Fn(Context, Target, Drained) -> Value`: turns the `Shock::MultiDrain`
//!   pairs into one `serde_json::Value` - per-target parsed events under
//!   `drained` (each with its `count`), the flattened event list under
//!   `events`, per-target event counts under `counts`, plus the run context
//!   (editor, water dir, port, server root, installed package count, synthetic
//!   extension state, targets).
//! - `Merge::Fn(Store, Mark, Target, Drained) -> Result<(), String>`: appends
//!   drained rows into the durable `Events::Ledger::Durable::Store::Struct`
//!   (one session per target) without duplicating rows the live socket reader
//!   already wrote: it reads the store rows added after `Mark` as a multiset
//!   and only appends the excess occurrences; a target with no drained rows
//!   still gets an empty session.
//! - `From_Store::Fn(Context, Target, Store) -> Result<Value, String>`:
//!   rebuilds the same result shape from the store's sessions, grouped by
//!   session path.
//! - Refuses a store export, register or append failure in `Merge` and
//!   `From_Store`, and a serialisation failure there (`Events_Export_Failed:
//!   <message>`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Non-JSON drain text is kept as a JSON string in `Fn` instead of failing
//!   the whole result.
//! - `Merge` skips a drain item that is not a JSON array or not an
//!   `Events::Record::Row::Struct`; it does not report skipped items.

pub mod Context;

pub mod Fn;

pub mod From_Store;

pub mod Merge;

pub mod Normalize_Row;
