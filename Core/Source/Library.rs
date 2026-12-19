//! # WaterCore: Water's generation core (no Rest, no napi, no CLI)
//!
//! ## What this is
//!
//! The light library behind `Water map`, `Water surface` and `Water emit`: the
//! shared token helpers and the generators. `Element/Mountain` depends on it as
//! a build-dependency so `CARGO_FEATURE_WATER_GENERATED` regenerates the
//! Generated/Override tree from Water's shipped maps at compile time without
//! pulling Rest, the addon or the CLI into Mountain.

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

#[path = "../../Configuration/Source/Code.rs"]
pub mod Code;

#[path = "../../Configuration/Source/File.rs"]
pub mod File;

#[path = "../../Configuration/Source/JSON.rs"]
pub mod JSON;

#[path = "../../Configuration/Source/Walk.rs"]
pub mod Walk;

#[path = "../../Configuration/Source/Token.rs"]
pub mod Token;

pub mod Home;

#[path = "../../Configuration/Source/Map.rs"]
pub mod Map;

#[path = "../../Configuration/Source/Surface.rs"]
pub mod Surface;

#[path = "../../Configuration/Source/Emit.rs"]
pub mod Emit;
