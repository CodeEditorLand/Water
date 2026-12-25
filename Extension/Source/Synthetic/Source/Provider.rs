//! # LibraryExtension::Synthetic::Source::Provider: Provider
//!
//! ## Contract
//!
//! - Leaf `Provider` of `LibraryExtension::Synthetic::Source`; the parent
//!   router contract applies.

/// Tracks the provider source so cargo rebuilds when it changes.
const Const:&str = include_str!("../../../Synthetic/Provider/Provider.ts");
