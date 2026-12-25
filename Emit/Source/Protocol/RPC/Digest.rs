//! # Emit::RPC::Digest: Digest category
//!
//! ## Contract
//!
//! - Declares `Digest`, `Dispatch_Digest`, `Gap_Digest`, `Method_Digest`; each
//!   child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the parent router contract
//!   applies.

pub mod Digest;

pub mod Dispatch_Digest;

pub mod Gap_Digest;

pub mod Method_Digest;
