//! # LibraryExtension::Synthetic::Source::Run: Run
//!
//! ## Contract
//!
//! - Leaf `Run` of `LibraryExtension::Synthetic::Source`; the parent router
//!   contract applies.

/// Tracks the runner source so cargo rebuilds when it changes.
const Const:&str = include_str!("../../../Synthetic/Run/Run.ts");
