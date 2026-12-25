//! # Emit::RPC::Token: Token category
//!
//! ## Contract
//!
//! - Declares `Dispatch_Tokens`, `Gap_Tokens`, `Method_Tokens`, `Shape_Tokens`;
//!   each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the parent router contract
//!   applies.

pub mod Dispatch_Tokens;

pub mod Gap_Tokens;

pub mod Method_Tokens;

pub mod Shape_Tokens;
