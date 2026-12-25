//! # Emit::Vine::Source::Protocol_Relative: Relative location of the VS Code extension host protocol source
//!
//! ## Contract
//!
//! - Leaf `Source::Protocol_Relative` of `Emit::Vine`; the parent router
//!   contract applies.

/// Relative location of the VS Code extension host protocol source.
pub(crate) const Const:&str = "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts";

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::RPC::Row::Struct as Row;
