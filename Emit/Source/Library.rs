//! # WaterEmit::Library: the generated-tree emitter crate root
//!
//! ## What this is
//!
//! The `Emit` generator lifted out of the Water Element so it builds on its
//! own: reads `<WaterDir>/maps/Mountain.json` and writes Mountain's
//! `Configuration/Generated/` tree (the `Surfaces.rs` row table, generic
//! `Contract.rs` runtime, per-surface defaults and indexes) plus the
//! `Generated/Water` and `Override/Water` overlays. Water re-exports it as
//! `Water::Emit`; `WaterCore` re-exports it as `WaterCore::Emit`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Emit` owns the refusals
//!   (`Map_Missing`, `Dictionary_Missing`, `Non_Schema_Surface`).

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

pub use Hosted::{Code, File, Walk};

pub mod Emit;
pub mod Readme;
