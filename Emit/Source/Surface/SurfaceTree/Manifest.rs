//! # Emit::SurfaceTree::Manifest: Manifest file recording the relative paths this generator emitted
//!
//! ## Contract
//!
//! - Leaf `Manifest` of `Emit::SurfaceTree`; the parent router contract applies.

use std::path::Path;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::Value;
use Syntactic::TypeScript::Machine;

/// Manifest file recording the relative paths this generator emitted.
pub(crate) const Const:&str = ".Water_Emit.json";
