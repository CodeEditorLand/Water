//! # Core::Surface::Artifact::Table::Skeleton: authored SurfaceTable.ts skeleton
//!
//! ## Contract
//!
//! - `Const:&str`: the authored `SurfaceTable.ts` skeleton the TypeScript
//!   machine patches; `include_str!` tracks it so cargo rebuilds when it
//!   changes.
//!
//! ## Limits
//!
//! - A compile-time string constant; it is not read at run time.

/// Authored `SurfaceTable.ts` skeleton the TypeScript machine patches;
/// `include_str!` tracks it so cargo rebuilds when it changes.
pub(super) const Const:&str = include_str!("../SurfaceTable.ts");
