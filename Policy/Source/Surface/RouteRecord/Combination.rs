//! # Policy::Surface::RouteRecord::Combination: combination rows and invariants
//!
//! ## Contract
//!
//! - `Preset` looks up one preset row.
//! - `Compile_For` derives the compile flavours for a combination row.
//! - `Validate_Combination` validates one four-dimension combination against the
//!   Route-Matrix invariants; the refusal names the offending field.
//!
//! ## Limits
//!
//! - Validation is purely tabular over the explicit dimension tables.

#[path = "Combination/Preset.rs"]
pub(in crate::Surface::RouteRecord) mod Preset;

#[path = "Combination/Compile_For.rs"]
pub(in crate::Surface::RouteRecord) mod Compile_For;

#[path = "Combination/Validate_Combination.rs"]
pub(in crate::Surface::RouteRecord) mod Validate_Combination;
