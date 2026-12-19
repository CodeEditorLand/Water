//! # WaterSchema::Library: the VS Code schema parser crate root
//!
//! ## What this is
//!
//! Placeholder for the parser that reads VS Code's `languageFeatures.ts` and
//! `extHost.api.impl.ts` and derives the Water surface schema. Compiles as a
//! stub until the parser lands.
//!
//! ## What it refuses
//!
//! - Nothing at this level: `Schema::Fn` returns `Not_Implemented` until the
//!   parser lands.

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

pub mod Schema;
