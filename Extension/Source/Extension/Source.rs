//! # LibraryExtension::Extension::Source: tracked Extension.ts source
//!
//! ## Contract
//!
//! - `Const:&str`: `include_str!` of `Extension.ts`, kept so cargo rebuilds
//!   when the source changes.
//!
//! ## Limits
//!
//! - Never read; only its presence forces a rebuild.

/// Tracks the extension source so cargo rebuilds when it changes.
pub(super) const Const:&str = include_str!("../../Extension.ts");
