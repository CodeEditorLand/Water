//! # Emit::Tables::Skeleton::UI_Skeleton: Authored `UI.ts` skeleton the TypeScript machine patches; `include_str!` tracks it so cargo rebuilds when it changes
//!
//! ## Contract
//!
//! - Leaf `Skeleton::UI_Skeleton` of `Emit::Tables`; the parent router contract
//!   applies.

/// Authored `UI.ts` skeleton the TypeScript machine patches; `include_str!`
/// tracks it so cargo rebuilds when it changes.
pub(crate) const Const:&str = include_str!("../../../UI.ts");

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;
