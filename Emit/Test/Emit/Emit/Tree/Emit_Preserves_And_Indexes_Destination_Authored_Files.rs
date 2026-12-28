//! # Emit::Test::Emit::Tree::Emit_Preserves_And_Indexes_Destination_Authored_Files: Proves pre-existing hand-authored override modules in the destination tree are preserved and indexed into `Override/Modu
//!
//! ## Contract
//!
//! - Leaf `Emit::Tree::Emit_Preserves_And_Indexes_Destination_Authored_Files`
//!   of `Emit::Test`; the parent router contract applies.

/// Proves pre-existing hand-authored override modules in the destination tree
/// are preserved and indexed into `Override/Module.rs` and
/// `Override/Matrix.rs` alongside source-copied modules.
#[test]
fn Fn() {

	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (_Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(Surface, "exact")],

		Some(&[Surface]),
	);

	let OverrideOut =
		Mountain.join("Configuration").join("Override").join("Water");

	std::fs::create_dir_all(crate::Support::Override::Override_Root::Fn(
		&WaterDir,
	))
	.expect("create source override root");

	std::fs::create_dir_all(&OverrideOut).expect("create destination override");

	let HandPath = OverrideOut.join("HandAuthored.rs");

	std::fs::write(
		&HandPath,

		"pub const TILE:&str = \"Mountain/HandAuthored\";\npub const SURFACE:&str = \
		 \"VSCodeAPI/hand\";\npub const MATCH:&str = \"override\";\n",
	)
	.expect("write hand-authored override");

	Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit");

	assert!(HandPath.is_file(), "hand-authored file must be preserved");

	assert_eq!(
		std::fs::read_to_string(&HandPath).expect("read hand-authored"),

		"pub const TILE:&str = \"Mountain/HandAuthored\";\npub const SURFACE:&str = \
		 \"VSCodeAPI/hand\";\npub const MATCH:&str = \"override\";\n",
		"hand-authored file must not be overwritten"
	);

	let Module = std::fs::read_to_string(OverrideOut.join("Module.rs"))
		.expect("override module index");

	assert!(
		Module.contains("HandAuthored"),

		"destination-authored module must be indexed: {Module}"
	);

	let Matrix = std::fs::read_to_string(OverrideOut.join("Matrix.rs"))
		.expect("override matrix");

	assert!(
		crate::Support::Text::Squash::Fn(&Matrix).contains(
			&crate::Support::Text::Squash::Fn(
				"(\"Mountain/HandAuthored\", \"VSCodeAPI/hand\", \"override\",)"
			)
		),

		"destination-authored row must be in the matrix: {Matrix}"
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
