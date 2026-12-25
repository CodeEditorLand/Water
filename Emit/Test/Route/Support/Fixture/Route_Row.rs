//! # Emit::Test::Support::Fixture::Route_Row: Builds one route ledger row
//!
//! ## Contract
//!
//! - Leaf `Support::Fixture::Route_Row` of `Emit::Test`; the parent router
//!   contract applies.

/// Builds one route ledger row.
pub(crate) fn Fn(
	ID:&str,

	Kind:&str,

	Status:&str,

	State:&str,

	Reason:&str,

	Evidence:&str,
) -> Value {
	json!({
		"Compile": "Static",
		"Evidence": Evidence,
		"ExtensionHost": "CocoonNode",
		"ID": ID,
		"Kind": Kind,
		"Reason": Reason,
		"Route": ID,
		"Shell": "Tauri",
		"State": State,
		"Status": Status,
		"Transport": "TauriIPC",
		"Workbench": "Static",
	})
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use ::Emit::{Emit, Route};
