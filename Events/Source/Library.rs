//! # Events: the probe's in-memory event store and parameters
//!
//! ## What this is
//!
//! Pure Rust (no napi): the `Row` record, the ring-bounded in-memory `Store`
//! (`Push`, `Take`, `MaxEvents`), the `Parameters` derived from the
//! environment, and `Serialize` (JSON array text). The napi addon is a thin
//! shell over this crate.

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

pub mod MaxEvents;

pub mod Parameters;

pub mod Push;

pub mod Row;

pub mod Serialize;

pub mod Store;

pub mod Take;
