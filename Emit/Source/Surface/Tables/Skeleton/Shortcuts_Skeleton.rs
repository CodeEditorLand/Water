//! # Emit::Tables::Skeleton::Shortcuts_Skeleton: Authored `Shortcuts.ts` skeleton the TypeScript machine patches; `include_str!` tracks it so cargo rebuilds when it chan
//!
//! ## Contract
//!
//! - Leaf `Skeleton::Shortcuts_Skeleton` of `Emit::Tables`; the parent router
//!   contract applies.

/// Authored `Shortcuts.ts` skeleton the TypeScript machine patches;
/// `include_str!` tracks it so cargo rebuilds when it changes.
pub(crate) const Const:&str = include_str!("../../../Shortcuts.ts");

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;
