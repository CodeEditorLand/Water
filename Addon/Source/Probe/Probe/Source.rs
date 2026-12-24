//! # Addon::Probe::Probe::Source: probe source tracking
//!
//! ## Contract
//!
//! - `Const:&str`: the TypeScript probe source text, tracked by `include_str!`
//!   so cargo rebuilds when it changes.
//!
//! ## Limits
//!
//! - Tracks the file only; it is not read at run time.

/// Probe source text tracked so cargo rebuilds when it changes.
pub(super) const Const:&str = include_str!("../../../Probe.ts");
