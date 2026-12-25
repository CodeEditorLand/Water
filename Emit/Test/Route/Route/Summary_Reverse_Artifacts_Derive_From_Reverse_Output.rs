//! # Emit::Test::Route::Summary_Reverse_Artifacts_Derive_From_Reverse_Output: Proves the reverse artifact list is derived from the reverse pass output: `Reverse.json` first, else the generated stub
//!
//! ## Contract
//!
//! - Leaf `Route::Summary_Reverse_Artifacts_Derive_From_Reverse_Output` of
//!   `Emit::Test`; the parent router contract applies.

/// Proves the reverse artifact list is derived from the reverse pass output:
/// `Reverse.json` first, else the generated stub files.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path();

	assert!(
		::Emit::Summary::Reverse_Artifacts::Fn(Dir).is_empty(),
		"no reverse output yields no artifacts"
	);

	let Generated = Dir.join("Reverse/Mountain/Generated");

	std::fs::create_dir_all(&Generated).expect("create generated dir");

	std::fs::write(Generated.join("hoverProvider.rs"), "// stub\n")
		.expect("write stub");

	std::fs::write(Generated.join("Matrix.rs"), "// matrix\n")
		.expect("write matrix");

	assert_eq!(
		::Emit::Summary::Reverse_Artifacts::Fn(Dir),
		vec![
			"Reverse/Mountain/Generated/Matrix.rs".to_string(),
			"Reverse/Mountain/Generated/hoverProvider.rs".to_string(),
		],
		"generated stubs derive the sorted artifact list"
	);

	std::fs::write(
		Dir.join("Reverse.json"),
		serde_json::to_string(&json!({
			"artifacts": [
				"Reverse/Mountain/Generated/Module.rs",
				"Reverse/Mountain/Generated/Matrix.rs",
			],
		}))
		.expect("reverse json"),
	)
	.expect("write reverse ledger");

	assert_eq!(
		::Emit::Summary::Reverse_Artifacts::Fn(Dir),
		vec![
			"Reverse/Mountain/Generated/Matrix.rs".to_string(),
			"Reverse/Mountain/Generated/Module.rs".to_string(),
		],
		"Reverse.json artifacts win over generated stubs"
	);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use ::Emit::{Emit, Route};
