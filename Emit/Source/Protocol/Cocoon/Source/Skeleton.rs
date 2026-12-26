//! # Emit::Cocoon::Source::Skeleton: The authored `MainContext.ts` skeleton the TypeScript machine patches; `include_str!` tracks it so cargo rebuilds when i
//!
//! ## Contract
//!
//! - Leaf `Source::Skeleton` of `Emit::Cocoon`; the parent router contract
//!   applies.

/// The authored `MainContext.ts` skeleton the TypeScript machine patches;
/// `include_str!` tracks it so cargo rebuilds when it changes.
pub(crate) const Const:&str = include_str!("../../../MainContext.ts");

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;
