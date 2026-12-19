//! # Surface::Library: the FeatureSurface map crate root
//!
//! ## Contract
//!
//! - Declares the `Surface` module; re-exports `Hosted::{Code, File, JSON,
//!   Walk}` and `Lexical::Token` for the generator.
//! - `MUST` build as a standalone crate: derives the `ProviderType` -> VS Code
//!   language-feature map from the parsed schema, gates every emitted
//!   identifier against that schema and writes
//!   `Generated/Water/<Interface>.{rs,json}`.
//! - Water re-exports the crate as `Water::Surface`; `Core` re-exports it as
//!   `Core::FeatureSurface` (`Core::Surface` is the identity owner).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Surface` owns the contract and
//!   refusals.
//! - `Core::Surface` is the separate surface identity owner; this crate owns
//!   only the FeatureSurface map generator.
//!
//! Crate root: this file declares the module and re-exports only.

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

pub use Hosted::{Code, File, JSON, Walk};
pub use Lexical::Token;

/// Derives the FeatureSurface map and generated lookup from the parsed schema.
pub mod Surface;
