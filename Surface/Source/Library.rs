//! # WaterSurface::Library: the FeatureSurface map crate root
//!
//! ## What this is
//!
//! The `Surface` generator lifted out of the Water Element so it builds on its
//! own: reads `ProviderType::Enum` variants, matches them to Mountain's
//! language-feature method files, translates through `maps/Mountain.json` to VS
//! Code surfaces and writes `Generated/Water/LanguageFeatures.{rs,json}`. Water
//! re-exports it as `Water::Surface`; `WaterCore` re-exports it as
//! `WaterCore::Surface`.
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
