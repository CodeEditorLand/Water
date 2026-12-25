//! # Emit::Cocoon::Source: Source category
//!
//! ## Contract
//!
//! - Declares `MainContext_Source`, `Method_Value`, `Shape_Value`, `Skeleton`;
//!   each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the parent router contract
//!   applies.

pub mod MainContext_Source;

pub mod Method_Value;

pub mod Shape_Value;

pub mod Skeleton;
