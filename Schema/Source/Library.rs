//! # WaterSchema::Library: the VS Code schema parser crate root
//!
//! ## What this is
//!
//! The parser that reads VS Code's `languageFeatures.ts` and
//! `extHost.api.impl.ts` with Rest/OXC and derives the Water surface schema:
//! the `ILanguageFeaturesService` interface fields and methods plus the exact
//! `languages.register*Provider` methods. `Fixture` emits parseable TypeScript
//! fixtures back from the parsed model.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Schema` owns the
//!   refusals.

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

pub mod Fixture;

pub mod Schema;
