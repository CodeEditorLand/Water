//! # Emit::Cocoon::Manifest: Manifest file recording the relative paths this generator emitted
//!
//! ## Contract
//!
//! - Leaf `Manifest` of `Emit::Cocoon`; the parent router contract applies.

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;

/// Manifest file recording the relative paths this generator emitted.
pub(crate) const Const:&str = ".Water_Emit.json";
