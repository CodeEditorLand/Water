//! # Emit::RPC::Record: Record category
//!
//! ## Contract
//!
//! - Declares `Dispatch_Row`, `Dispatch_Rows`, `Gap_Row`, `Gap_Rows`,
//!   `Method_Row`, `Method_Rows`; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the parent router contract
//!   applies.

pub mod Dispatch_Row;

pub mod Dispatch_Rows;

pub mod Gap_Row;

pub mod Gap_Rows;

pub mod Method_Row;

pub mod Method_Rows;
