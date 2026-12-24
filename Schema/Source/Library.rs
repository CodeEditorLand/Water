//! # Schema::Library: the VS Code schema parser facade
//!
//! ## Contract
//!
//! - Re-exports the VS Code TypeScript schema parser `Rest::Schema` and its
//!   procedural `Fixture` generator from the product plane, plus
//!   `Hosted::{File, JSON}`.
//! - `MUST` keep the `Schema::Schema::...` module root and the
//!   `Schema::Fixture::...` paths resolving; Water consumers use the current
//!   `Rest::Schema` item paths (for example
//!   `Schema::Schema::Shape::Model::Struct` and
//!   `Schema::Schema::Inventory::Parse::Protocol::Fn`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Rest::Schema` and `Fixture` own
//!   their refusals.
//! - `Crate root:` this file declares no modules; it only re-exports.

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

pub use Hosted::{File, JSON};
pub use Rest::{Schema, Schema::Fixture};
