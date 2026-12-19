//! # WaterFlow::Library: the fixpoint flow and selfcheck crate root
//!
//! ## What this is
//!
//! Two owners lifted out of the Water CLI:
//!
//! - `Flow`: the two-way fixpoint over a Water directory. Each pass runs schema
//!   -> surface -> emit -> coverage -> reverse -> parity -> optional live
//!   harness (then re-reads events and repeats coverage/reverse/parity), then
//!   digests `schema.json`, optional `policy.json`, `coverage.json`,
//!   `reverse.json`, `parity.json` and `Harness/events.json`; the loop stops
//!   when the digest repeats (stable) or the pass cap is reached, and writes
//!   `<WaterDir>/flow.json`. `Flow::Live` enables the live harness per pass
//!   (probe from `WATER_PROBE_PATH` or `<WaterDir>/debug/probe.node`).
//! - `Selfcheck`: runs coverage/reverse/parity, proves reverse and parity are
//!   byte-deterministic across two runs, checks `policy.json` and `receipts/`
//!   exist, and writes `<WaterDir>/selfcheck.json`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Flow` and `Selfcheck`
//!   own the refusals.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

pub use Hosted::{File, JSON, Walk};

pub mod Flow;

pub mod Selfcheck;
