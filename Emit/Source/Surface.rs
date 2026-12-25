//! # Emit::Surface: surface, table and string emitters
//!
//! ## Contract
//!
//! - Declares `Escape`, `SurfaceTree`, `Tables` and `Wind`; each child owns its
//!   contract (Rust string escaping, one Element's typed TypeScript surface
//!   tree, Water's typed ledger tables and Wind's generated surface tree).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its refusals and
//!   inputs.

pub mod Escape;

pub mod SurfaceTree;

pub mod Tables;

pub mod Wind;
