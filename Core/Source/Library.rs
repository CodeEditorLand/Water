//! # Core: Water's generation core (no Rest, no napi, no CLI)
//!
//! ## Contract
//!
//! - Declares the light library behind `Water map`, `Water surface` and `Water
//!   emit`: the shared token helpers and the generators.
//! - `Element/Mountain` MUST depend on it only as a build-dependency, so
//!   `CARGO_FEATURE_WATER_GENERATED` regenerates the Generated/Override tree
//!   from Water's shipped maps at compile time.
//! - MUST NOT pull Rest, the napi addon or the CLI into Mountain.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Home`, `Join` and `Surface` own
//!   the implementation.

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

pub mod Home;
pub mod Input;
pub mod Join;
pub mod Surface;

pub use Map::Map;
pub use ::Surface::Surface as FeatureSurface;
pub use Emit::Emit;
