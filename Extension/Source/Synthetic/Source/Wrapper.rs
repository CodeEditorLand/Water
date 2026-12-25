//! # LibraryExtension::Synthetic::Source::Wrapper: Wrapper
//!
//! ## Contract
//!
//! - Leaf `Wrapper` of `LibraryExtension::Synthetic::Source`; the parent router
//!   contract applies.

/// Tracks the wrapper source so cargo rebuilds when it changes.
const Const:&str = include_str!("../../../Synthetic/Wrapper/Wrapper.ts");
