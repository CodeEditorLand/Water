//! # Emit::Library: the generated-tree emitter crate root
//!
//! ## Contract
//!
//! - Declares `Emit`, `Escape` and `Readme` and re-exports `Hosted::{Code,
//!   File, Walk}`.
//! - `MUST` build as a standalone crate: `Emit::Fn` reads
//!   `<WaterDir>/maps/Mountain.json` and writes Mountain's
//!   `Configuration/Generated/` tree (`Surfaces.rs`, `Contract.rs`, per-surface
//!   defaults and indexes) plus the `Generated/Water` and `Override/Water`
//!   overlays.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Emit` owns the refusals
//!   (`Map_Missing`, `Dictionary_Missing`, `Non_Schema_Surface`).
//! - Water's Configuration and Core crate roots re-export `Emit::Emit`.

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
pub mod Escape;
pub mod Readme;
