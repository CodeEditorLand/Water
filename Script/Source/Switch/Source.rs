//! # Script::Switch::Source: tracked Switch.ts source
//!
//! ## Contract
//!
//! - `Const:&str`: `include_str!` of `Switch/Switch.ts`, kept so cargo rebuilds
//!   when the source changes.
//!
//! ## Limits
//!
//! - Never read; only its presence forces a rebuild.

/// Tracks the script source so cargo rebuilds when it changes.
pub(super) const Const:&str = include_str!("../../Switch/Switch.ts");
