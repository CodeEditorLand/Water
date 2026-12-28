//! # Emit::SurfaceTree::SurfaceTable_Skeleton: Authored `SurfaceTable.ts` skeleton the TypeScript machine patches; `include_str!` tracks it so cargo rebuilds when it c
//!
//! ## Contract
//!
//! - Leaf `SurfaceTable_Skeleton` of `Emit::SurfaceTree`; the parent router
//!   contract applies.

/// Authored `SurfaceTable.ts` skeleton the TypeScript machine patches;
/// `include_str!` tracks it so cargo rebuilds when it changes.
pub(crate) const Const:&str = include_str!("../../SurfaceTable.ts");

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::Value;

use Syntactic::TypeScript::Machine;
