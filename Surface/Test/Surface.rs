//! # Surface::Test::Surface: schema-driven surface contract
//!
//! ## Contract
//!
//! - Proves exact schema-derived field keys and `VSCodeAPI/languages/<method>`
//!   values for the `ProviderType` -> `ILanguageFeaturesService` map,
//!   schema-derived artifact and function names (`ILanguageFeaturesService`),
//!   explicit omission of variants without a schema field, and that only the
//!   typed `.rs` projection is emitted (no `.json` mirror).
//! - Proves `Gate` accepts valid schema names and refuses an invented map key,
//!   surface method or artifact name (`Naming gate refused`).
//! - Proves `Fn` refuses a mapped variant whose schema field is missing
//!   (`hoverProvider`) and resolves all 32 mapped variants on the real repo.
//! - `MUST` fail when a key or method is not verbatim in the parsed VS Code
//!   schema or an artifact is named by hand (mechanism: `assert!` /
//!   `assert_eq!` panics).
//!
//! ## Limits
//!
//! - TypeScript schema fixtures are generated at test time by `Schema::Fixture`
//!   from the parsed VS Code schema; no hand-written TS fixture is checked in.
//! - `Test/Fixtures/ProviderType.rs` is a checked-in hand-written fixture used
//!   for the temporary tree; the real-repo test reads `Element/Common` and
//!   `Element/Mountain` under the Land root.
//! - Tests write only under temporary directories and do not modify the repo.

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

#[path = "Surface/Surface.rs"]
pub mod Surface;

#[path = "Surface/Gate.rs"]
pub mod Gate;

#[path = "Surface/Support.rs"]
mod Support;
