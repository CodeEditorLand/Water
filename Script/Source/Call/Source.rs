//! # Script::Call::Source: tracked Call.ts source
//!
//! ## Contract
//!
//! - `Const:&str`: `include_str!` of `Call/Call.ts`, kept so cargo rebuilds
//!   when the source changes.
//!
//! ## Limits
//!
//! - Never read; only its presence forces a rebuild.

/// Tracks the script source so cargo rebuilds when it changes.
pub(super) const Const:&str = include_str!("../../Call/Call.ts");
