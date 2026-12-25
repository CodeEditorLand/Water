//! # Emit::Tables::Read: Read category
//!
//! ## Contract
//!
//! - Declares `Policy_Rows`, `Protocol_Rows`, `Read`, `Shortcut_Rows`,
//!   `UI_Rows`; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the parent router contract
//!   applies.

pub mod Policy_Rows;

pub mod Protocol_Rows;

pub mod Read;

pub mod Shortcut_Rows;

pub mod UI_Rows;
