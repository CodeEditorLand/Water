//! # Shock::Batch: per-target failure encoding and multi-target batches
//!
//! ## Contract
//!
//! - `Failure` encodes per-target failures as `Error:<message>` or a JSON error
//!   object.
//! - `Multi` runs one operation across targets concurrently, preserving order.
//! - `MultiDrain` drains several targets concurrently.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Failure;

pub mod Multi;

pub mod MultiDrain;
