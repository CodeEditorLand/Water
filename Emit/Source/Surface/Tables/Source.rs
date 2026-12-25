//! # Emit::Tables::Source: Source category
//!
//! ## Contract
//!
//! - Declares `Policy_Source`, `Protocol_Source`, `Shortcuts_Source`,
//!   `UI_Source`; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the parent router contract
//!   applies.

pub mod Policy_Source;

pub mod Protocol_Source;

pub mod Shortcuts_Source;

pub mod UI_Source;
