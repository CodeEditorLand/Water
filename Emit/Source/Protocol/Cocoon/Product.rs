//! # Emit::Cocoon::Product: Product category
//!
//! ## Contract
//!
//! - Declares `ProductRow`, `Read_Products`; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the parent router contract
//!   applies.

pub mod ProductRow;

pub mod Read_Products;
