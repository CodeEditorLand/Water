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

pub(in crate::Surface::RouteRecord) mod Preset;

pub(in crate::Surface::RouteRecord) mod Compile_For;

pub(in crate::Surface::RouteRecord) mod Validate_Combination;
