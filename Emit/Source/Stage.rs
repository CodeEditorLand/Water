//! # Emit::Stage: generated-tree emit stage, gate, tree contract and writer
//!
//! ## Contract
//!
//! - Declares `Emit`, `Gate`, `Tree` and `Write`; each child owns its contract
//!   (Mountain's generated tree, the product-boundary gate, the per-Element
//!   tree contract and the inlining writer).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its refusals and
//!   inputs.

pub mod Emit;

pub mod Gate;

pub mod Tree;

pub mod Write;
