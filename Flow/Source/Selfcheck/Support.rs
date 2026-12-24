//! # Flow::Selfcheck::Support: selfcheck helpers
//!
//! ## Contract
//!
//! - `Counts` sums `test result:` lines into passed, failed and suite counts.
//! - `Tail` returns the last few non-empty lines of `Text`, for compact error
//!   details.
//! - `Canonical` canonicalises `Path` when possible, otherwise keeps it
//!   unchanged.
//! - `Scratch_Dir` creates a unique scratch path under the system temporary
//!   directory.
//! - `Check` appends one check record.
//! - `Determinism` compares a second run's output file bytes with the first
//!   run's bytes and records the determinism check.
//!
//! ## Limits
//!
//! - Helpers write nothing outside the scratch directory they own.

pub(in crate::Selfcheck) mod Counts;

pub(in crate::Selfcheck) mod Tail;

pub(in crate::Selfcheck) mod Canonical;

pub(in crate::Selfcheck) mod Scratch_Dir;

pub(in crate::Selfcheck) mod Check;

pub(in crate::Selfcheck) mod Determinism;
