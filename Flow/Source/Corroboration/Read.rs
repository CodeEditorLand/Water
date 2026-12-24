//! # Flow::Corroboration::Read: source readers for corroboration rows
//!
//! ## Contract
//!
//! - `Policy_Witnesses` reads `<Target>/Policy.json` `surfaces[]` and maps each
//!   surface to its non-empty witness.
//! - `Oracle_Surfaces` reads `<Target>/OracleExecution.json` `cases[]` and
//!   returns the observed surfaces whose leaf matches a normalized suite or
//!   test-file stem.
//! - `Replay_Surfaces` reads `<Target>/Replay.json` `diffs[]` and returns the
//!   surfaces named by replay diff rows.
//! - `Probe_Ports` reads the observed events ledger and returns the event
//!   `Port` names.
//! - `Unobservable_Witnesses` reads optional `<Target>/Unobservable.json` rows
//!   `{Surface, Witness}` and maps each surface to its non-empty witness.
//!
//! ## Limits
//!
//! - Missing optional files yield empty sets; malformed JSON is refused.

pub(in crate::Corroboration) mod Policy_Witnesses;

pub(in crate::Corroboration) mod Oracle_Surfaces;

pub(in crate::Corroboration) mod Replay_Surfaces;

pub(in crate::Corroboration) mod Probe_Ports;

pub(in crate::Corroboration) mod Unobservable_Witnesses;
