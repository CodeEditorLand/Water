//! # Policy::Source::Host: protocol host-node helpers
//!
//! ## Contract
//!
//! - `Parts` splits a host node id into its channel and method.
//! - `Method_For` resolves a node to its protocol host method.
//!
//! ## Limits
//!
//! - Schema index: declaration file; `Parts` and `Method_For` own their
//!   refusals.

/// Resolve a host node to its protocol method.
pub mod Method_For;

/// Split a host node id.
pub mod Parts;
