//! # LibraryExtension::Build::Policy::Is_Skip: Is Skip
//!
//! ## Contract
//!
//! - Leaf `Is_Skip` of `LibraryExtension::Build::Policy`; the parent router
//!   contract applies.

/// Whether a surface is excluded from execution: Skip strategy, legacy Skip
/// flag, or External effect (never invoked by the extension).
pub(super) fn Fn(Surface:&Policy_Surface) -> bool {

	Surface.Skip || Surface.Strategy == "Skip" || Surface.Effect == "External"
}

use super::Policy_Surface::Struct as Policy_Surface;
