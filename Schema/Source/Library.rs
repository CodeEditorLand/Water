//! # Schema::Library: the VS Code schema parser crate root
//!
//! ## Contract
//!
//! - Declares `Fixture` and `Schema` and re-exports `Hosted::{File, JSON}`.
//! - `MUST` build as a standalone crate: `Schema` parses VS Code's
//!   `languageFeatures.ts`, `extHost.api.impl.ts` and `vscode.d.ts` with
//!   Rest/OXC into the Water surface schema (the `ILanguageFeaturesService`
//!   interface fields and methods, the exact `languages.register*Provider`
//!   methods and the exported `vscode.d.ts` API functions), and `Fixture`
//!   emits parseable TypeScript fixtures back from the parsed model.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Schema` and `Fixture` own their
//!   refusals.
//! - `Crate root:` this file declares the module tree and retains the existing
//!   `pub use Hosted::{File, JSON}` re-export.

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

/// Procedural TypeScript fixture generator.
pub mod Fixture;

/// VS Code TypeScript schema parser.
pub mod Schema;
