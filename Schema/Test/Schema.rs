//! # Schema::Test::Schema: parser contract
//!
//! ## Contract
//!
//! - Tests the AST parser against both the vendored VS Code files and small
//!   fixtures: exact interface fields, exact `languages.register*Provider`
//!   method names, near-duplicates kept distinct, the written `Schema.json`,
//!   `vscode.d.ts` API functions, `API_Params` and `Types` counts, plus
//!   `extHost.protocol.ts` channels, aliases, rich method signatures,
//!   structured `Method.Params`/`Return`, `Inventory::Shape_Signatures` and
//!   `Unified::Parse::Fn` equivalence.
//! - `MUST` fail when a count, name or shape does not match VS Code (mechanism:
//!   `assert_eq!`/`assert!` panics).
//!
//! ## Limits
//!
//! - Reads the vendored Editor sources and `Test/Fixtures`; those files must
//!   exist for the suite to run.
//! - Pins exact counts (32 fields, 35 methods, 156 API entries, 123 API keys,
//!   306 interfaces, 123 classes, 65 enums, 20 aliases, 15 namespaces, 93
//!   variables, 156 functions, 55 events, 89 channels, 565 channel methods, 171
//!   shapes, 173 shape signatures); a vendored Editor update requires updating
//!   them.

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

#[path = "Schema/Parse.rs"]
pub mod Parse;

#[path = "Schema/Write.rs"]
pub mod Write;

#[path = "Schema/Dts.rs"]
pub mod Dts;

#[path = "Schema/Protocol.rs"]
pub mod Protocol;

#[path = "Schema/Unified.rs"]
pub mod Unified;

#[path = "Schema/Support.rs"]
mod Support;
