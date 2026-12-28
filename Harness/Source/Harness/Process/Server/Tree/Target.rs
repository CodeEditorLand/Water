//! # Harness::Harness::Process::Server::Tree::Target: Target
//!
//! ## Contract
//!
//! - Leaf `Target` of `Harness::Harness::Process::Server::Tree`; the parent
//!   router contract applies.

/// Rest's `Layout::Default` target tree for `RestRoot` (unresolved):
/// `Element/Rest/Target/Microsoft/VSCode`.
pub fn Fn(RestRoot:&Path) -> PathBuf {

	RestRoot.join(Rest::Layout::Default::Fn::Fn().Target)
}

use std::path::{Path, PathBuf};
