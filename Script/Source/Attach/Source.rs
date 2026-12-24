//! # Script::Attach::Source: tracked Attach.ts source
//!
//! ## Contract
//!
//! - `Const:&str`: `include_str!` of `Attach/Attach.ts`, kept so cargo rebuilds
//!   when the source changes.
//!
//! ## Limits
//!
//! - Never read; only its presence forces a rebuild.

/// Tracks the script source so cargo rebuilds when it changes.
pub(super) const Const:&str = include_str!("../../Attach/Attach.ts");
