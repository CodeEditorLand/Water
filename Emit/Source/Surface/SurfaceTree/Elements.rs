//! # Emit::SurfaceTree::Elements: Sorted Element names that consume the shared TypeScript surface tree
//!
//! ## Contract
//!
//! - Leaf `Elements` of `Emit::SurfaceTree`; the parent router contract
//!   applies.

/// Sorted Element names that consume the shared TypeScript surface tree.
///
/// Empty at HEAD: `Wind` dropped its `Configuration/Generated` target (dead
/// output removed from `Water Emit`), so `Emit::Fn` emits no per-Element
/// shared TS tree. `Write_Element` stays as the explicit generator for callers
/// and tests.
pub fn Fn() -> &'static [&'static str] { &[] }

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::Value;

use Syntactic::TypeScript::Machine;
