//! # Environment::Environment::Manifest: provisioned environment manifest
//!
//! ## Contract
//!
//! - `Fn(EditorAbs:&Path, Role:&str, Installed:usize, Roots:&BBTreeMap<String,
//!   String>) -> serde_json::Value`: the `Manifest.json` written for a
//!   provisioned environment with keys `editor`, `ephemeral`, `installed`,
//!   `names`, `role`, `roles`, `rootCount` and `roots`.
//!
//! ## Limits
//!
//! - A pure JSON builder; it does not verify installed packages.

/// The `Manifest.json` written for a provisioned environment.
pub(super) fn Fn(
	EditorAbs:&Path,

	Role:&str,

	Installed:usize,

	Roots:&BBTreeMap<String, String>,
) -> serde_json::Value {

	serde_json::json!({
		"editor": EditorAbs.to_string_lossy(),
		"ephemeral": true,
		"installed": Installed,
		"names": Roots.keys().collect::<Vec<_>>(),
		"role": Role,
		"roles": super::Support::Roles::Const,
		"rootCount": Roots.len(),
		"roots": Roots
	})
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
