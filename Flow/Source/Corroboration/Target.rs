//! # Flow::Corroboration::Target: target resolution and witness helpers
//!
//! ## Contract
//!
//! - `Target_Dir` resolves the directory holding `Coverage.json` /
//!   `RouteState.json` / `Corroboration.json`.
//! - `Witness_Of` chooses the Policy witness: non-empty `Reason`, else the
//!   first non-empty `Evidence` entry.
//! - `Normalize_Oracle` normalizes a suite name, test-file stem or surface leaf
//!   for oracle mapping.
//!
//! ## Limits
//!
//! - Normalization is lowercase with every `Shape` removed.

pub(in crate::Corroboration) mod Target_Dir;

pub(in crate::Corroboration) mod Witness_Of;

pub(in crate::Corroboration) mod Normalize_Oracle;
