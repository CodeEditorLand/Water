//! # Emit::RPC::Header: Header category
//!
//! ## Contract
//!
//! - Declares `Mountain_Header`, `Vine_Header`, `Vine_Module_Header`; each
//!   child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the parent router contract
//!   applies.

pub mod Mountain_Header;

pub mod Vine_Header;

pub mod Vine_Module_Header;
