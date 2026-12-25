//! # Emit::SurfaceTree::Source: Source category
//!
//! ## Contract
//!
//! - Declares `Module_Source`, `Override_Readme`, `Row_Value`,
//!   `Surface_Source`; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the parent router contract
//!   applies.

pub mod Module_Source;

pub mod Override_Readme;

pub mod Row_Value;

pub mod Surface_Source;
