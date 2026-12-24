//! # Core::Surface::Union: surface set unions
//!
//! ## Contract
//!
//! - `Union::Fn(Left, Right)`: union of two surface sets.
//! - `Union_Declared::Fn(Model, Dictionary)`: declared surfaces union the
//!   exact `Dictionary.json` surfaces, excluding dictionary aliases of schema
//!   callable methods.
//! - `Union_Declared_All::Fn(Model, Dictionary)`: declared surfaces union every
//!   dictionary surface (aliases included).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Union;

pub mod Union_Declared;

pub mod Union_Declared_All;
