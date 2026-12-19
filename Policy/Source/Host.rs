//! # Policy::Host: protocol host-node helpers
//!
//! ## What this is
//!
//! Declares the host-node children: `Parts` splits a host node id into its
//! channel and method, and `Method_For` resolves a node to its protocol host
//! method.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   refusals.

/// Resolve a host node to its protocol method.
pub mod Method_For;

/// Split a host node id.
pub mod Parts;
