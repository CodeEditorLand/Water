//! # LibraryExtension::Synthetic::Fragment::CallSites_Note: Call Sites Note
//!
//! ## Contract
//!
//! - Leaf `CallSites_Note` of `LibraryExtension::Synthetic::Fragment`; the
//!   parent router contract applies.

/// Call-site prose fragment, kept in its own file.
pub(in crate::Synthetic) const Const:&str =
	include_str!("../../../Assets/Synthetic/CallSites.md");
