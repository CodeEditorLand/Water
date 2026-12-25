//! # Emit::RPC::Source: Source category
//!
//! ## Contract
//!
//! - Declares `Mountain_Source`, `Mountain_Source_With`, `Source`,
//!   `Vine_Module_Source`, `Vine_Source`, `Write_Vine`; each child owns its
//!   contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the parent router contract
//!   applies.

pub mod Mountain_Source;

pub mod Mountain_Source_With;

pub mod Source;

pub mod Vine_Module_Source;

pub mod Vine_Source;

pub mod Write_Vine;
