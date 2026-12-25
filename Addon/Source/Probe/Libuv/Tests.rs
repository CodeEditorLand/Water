//! # Addon::Probe::Libuv::Tests: handle formatting and snapshot checks
//!
//! ## Contract
//!
//! - Checks that formatting sorts names and counts duplicates, an empty list
//!   formats as the empty string, collecting outside a Node host degrades to an
//!   unavailable snapshot, and recording while unarmed returns the count.
//! - Leaves: `Format_Counts_And_Sorts_Handles`, `Format_Empty_Is_Empty`,
//!   `Collect_Without_Node_Is_Unavailable_And_Empty`,
//!   `Snapshot_When_Unarmed_Returns_Count`.
//!
//! ## Limits
//!
//! - In-process unit checks only; no Node host required.

/// Formatting sorts names and counts duplicates.
mod Format_Counts_And_Sorts_Handles;

/// An empty list formats as the empty string.
mod Format_Empty_Is_Empty;

/// Collecting outside a Node host degrades to an unavailable snapshot.
mod Collect_Without_Node_Is_Unavailable_And_Empty;

/// Recording a snapshot while unarmed is a no-op that returns the count.
mod Snapshot_When_Unarmed_Returns_Count;
