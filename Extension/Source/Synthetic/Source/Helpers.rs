//! # LibraryExtension::Synthetic::Source::Helpers: Helpers
//!
//! ## Contract
//!
//! - Leaf `Helpers` of `LibraryExtension::Synthetic::Source`; the parent router
//!   contract applies.

/// Tracks the helper source so cargo rebuilds when it changes.
const Const:&str = include_str!("../../../Synthetic/Helpers/Helpers.ts");
