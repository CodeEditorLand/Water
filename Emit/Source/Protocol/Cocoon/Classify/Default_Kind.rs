//! # Emit::Cocoon::Classify::Default_Kind: Default classification kind for every declared method: a workbench-owned call forwarded to Mountain/Vine
//!
//! ## Contract
//!
//! - Leaf `Classify::Default_Kind` of `Emit::Cocoon`; the parent router
//!   contract applies.

/// Default classification kind for every declared method: a workbench-owned
/// call forwarded to Mountain/Vine. `Upstream` remains a reserved table kind
/// for schema compatibility but is no longer emitted.
pub(crate) const Const:&str = "Relay";

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;
