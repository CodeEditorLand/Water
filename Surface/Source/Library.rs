//! # WaterSurface::Library: the FeatureSurface map crate root
//!
//! ## What this is
//!
//! The `Surface` generator lifted out of the Water Element so it builds on its
//! own: reads `ProviderType::Enum` variants, derives the exact VS Code
//! language-feature table from the `WaterSchema` parsed schema (field names ->
//! `VSCodeAPI/languages/<register method>`), gates every emitted identifier
//! against the schema and writes
//! `Generated/Water/<ILanguageFeaturesService>.{rs,json}`. Water re-exports it
//! as `Water::Surface`; `WaterCore` re-exports it as
//! `WaterCore::FeatureSurface` (`WaterCore::Surface` is the identity owner).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Surface` owns the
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

pub use Hosted::{Code, File, JSON, Walk};
pub use Lexical::Token;

pub mod Surface;
