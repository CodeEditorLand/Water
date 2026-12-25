//! # Emit::SurfaceTree::Read: Read category
//!
//! ## Contract
//!
//! - Declares `Field`, `Flag`, `Read_Rows`, `Row`; each child owns its
//!   contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the parent router contract
//!   applies.

pub mod Field;

pub mod Flag;

pub mod Read_Rows;

pub mod Row;
