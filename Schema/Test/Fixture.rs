//! # Schema::Test::Fixture: procedural fixture contract
//!
//! ## Contract
//!
//! - Tests the procedural TypeScript fixture generator: round-trip of the real
//!   parsed schema (`Schema -> Fixture -> Schema`), deterministic golden
//!   output, filtered variants dropping a field, and refusal of malformed
//!   models.
//! - `MUST` fail when an identifier, signature, field or target is lost or
//!   altered after regeneration (mechanism: `assert_eq!`/`assert!` panics).
//!
//! ## Limits
//!
//! - Reads the vendored Editor `languageFeatures.ts` and `extHost.api.impl.ts`
//!   from the repository; those files must exist for the real-model tests.
//! - Compares minimal fixtures against inline expected strings; a formatting
//!   change in the OXC codegen output requires updating them.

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

#[path = "Fixture/Fixture.rs"]
pub mod Fixture;

#[path = "Fixture/Support.rs"]
mod Support;
