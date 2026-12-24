//! # Core::Test::Surface: surface identity owner contract
//!
//! ## Contract
//!
//! - Fixture `Model()` feeds tests for `Declared`/`Callable`/`Fields`/`API`/
//!   `Declared_All`/`Symbols`, dictionary extraction and validation, aliases
//!   and unions, exact schema-first normalization, `Gate`/`Gate_All` refusals,
//!   deterministic declared-left-join rows (`Join::Plain`, `Join::Model`) and
//!   metadata kind mapping.
//! - Observed `Coverage.json` surfaces (`ExtHostRPC/MainThreadChatAgentsShape2`
//!   and `VSCodeAPI/comments/createCommentController`) augment
//!   `Dictionary::Augment` and `Surface::Table` deterministically while bare
//!   schema symbols (`registerHoverProvider`) are pruned and ignored.
//! - `MUST` fail when ordering is non-deterministic, a declared row or
//!   unmatched observed row is dropped, or an alias/gate classification is
//!   wrong (mechanism: `assert_eq!`/`assert!` panics).
//!
//! ## Limits
//!
//! - Tests the in-memory `Core::Surface` functions only; no file I/O or build
//!   is exercised.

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

#[path = "Surface/Schema.rs"]
pub mod Schema;

#[path = "Surface/Join.rs"]
pub mod Join;

#[path = "Surface/Artifact.rs"]
pub mod Artifact;

#[path = "Surface/Support.rs"]
mod Support;
