//! # ResearchKeys::Library: research-only source keys and boundary gate
//!
//! ## Contract
//!
//! - Declares the research-only `Keys` fixture generator, its `Row` shape, the
//!   `Ledger` readers and the `Boundary` product/driver separation gate.
//! - `MUST` stay outside the Land workspace and outside product
//!   `Configuration/Generated`, `Configuration/Override` and `Source`; the
//!   crate exists only to drive the research driver.
//! - `MUST NOT` re-export anything (`no pub use`) and `MUST NOT` write product
//!   rows or generated contracts.
//! - Refuses nothing at this level: `Keys`, `Ledger` and `Boundary` own their
//!   refusals.
//!
//! ## Limits
//!
//! - Reads existing ledgers only; no hand-rolled VS Code TypeScript parser and
//!   no live runtime observation.
//! - Research-only: nothing here may be consumed by the final product build.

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

pub mod Boundary;

pub mod Keys;

pub mod Ledger;

pub mod Row;
