//! # Core::Surface::Name: surface name normalization and gates
//!
//! ## Contract
//!
//! - `Normalize::Fn(Name, Declared)`: normalizes one observed port 1:1 to an
//!   exact declared surface (whole port or final `/` segment).
//! - `Normalize_Preferred::Fn(Name, Schema, Dictionary)`: schema-first
//!   normalization (schema symbols before dictionary surfaces).
//! - `Ident_Valid::Fn(Name)`: whether `Name` can be passed to
//!   `proc_macro2::Ident::new` without a panic.
//! - `Gate::Fn(Name, Model, Dictionary)` and `Gate_All::Fn(Surfaces, Model,
//!   Dictionary)`: naming gates for emitted identifiers.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Gate;

pub mod Gate_All;

pub mod Ident_Valid;

pub mod Normalize;

pub mod Normalize_Preferred;
