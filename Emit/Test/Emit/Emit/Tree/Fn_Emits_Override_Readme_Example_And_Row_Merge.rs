//! # Emit::Test::Emit::Tree::Fn_Emits_Override_Readme_Example_And_Row_Merge: Checks the override README example, copied override module and row merge
//!
//! ## Contract
//!
//! - Leaf `Emit::Tree::Fn_Emits_Override_Readme_Example_And_Row_Merge` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks the override README example, copied override module and row merge.
#[test]
fn Fn() {

	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(Surface, "exact")],

		Some(&[Surface]),
	);

	let OverrideRoot = crate::Support::Override::Override_Root::Fn(&WaterDir);

	std::fs::create_dir_all(&OverrideRoot).expect("create override root");

	crate::Support::Override::Write_Overrides::Fn(
		&WaterDir,

		&format!(
			"pub const OVERRIDES:&[Row] = &[Row {{ Surface: \"{Surface}\", \
			 Provider: \"Native\", State: \"Override\" }}];"
		),
	);

	let OverrideFile = OverrideRoot.join(format!("{Surface}.rs"));

	if let Some(Parent) = OverrideFile.parent() {
		std::fs::create_dir_all(Parent).expect("create override parent");
	}

	std::fs::write(
		&OverrideFile,

		format!(
			"pub const TILE:&str = \"Mountain/{Surface}\";\npub const \
			 SURFACE:&str = \"{Surface}\";\npub const MATCH:&str = \
			 \"exact\";\n"
		),
	)
	.expect("write override");

	assert_eq!(
		Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit"),

		7,

		"surface + surfaces + contract + module + matrix + override copy + \
		 override mirror"
	);

	let Readme = OverrideRoot.join("README.md");

	assert!(Readme.is_file(), "override README must be emitted");

	let Text = std::fs::read_to_string(&Readme).expect("read readme");

	assert!(Text.contains("impl Surface for Override"), "{Text}");

	assert!(
		Text.contains("use crate::Generated::Index::Contract::Surface;"),

		"{Text}"
	);

	assert!(Text.contains("OVERRIDES"), "{Text}");

	assert!(Text.contains("Provider: \"Native\""), "{Text}");

	let OverrideOut =
		Mountain.join("Configuration").join("Override").join("Water");

	assert!(
		OverrideOut.join(format!("{Surface}.rs")).is_file(),

		"override file must be copied"
	);

	assert!(
		!OverrideOut.join("README.md").exists(),

		"README is docs, not a copied override"
	);

	assert!(
		!OverrideOut.join("Overrides.rs").exists(),

		"Overrides.rs is row input, not a copied override module"
	);

	let OverrideModule = std::fs::read_to_string(OverrideOut.join("Module.rs"))
		.expect("override module index");

	assert!(
		OverrideModule.contains("VSCodeAPI_window_showInformationMessage"),

		"{OverrideModule}"
	);

	let OverrideMatrix = std::fs::read_to_string(OverrideOut.join("Matrix.rs"))
		.expect("override matrix");

	assert!(
		crate::Support::Text::Squash::Fn(&OverrideMatrix).contains(
			&crate::Support::Text::Squash::Fn(&format!(
				"(\"Mountain/{Surface}\", \"{Surface}\", \"exact\",)"
			))
		),

		"{OverrideMatrix}"
	);

	let SurfacesText = std::fs::read_to_string(
		crate::Support::Override::Generated::Fn(&Mountain).join("Surfaces.rs"),
	)
	.expect("surfaces");

	assert!(
		crate::Support::Text::Squash::Fn(&SurfacesText).contains(
			&crate::Support::Text::Squash::Fn(&format!(
				"Row{{Surface:\"{Surface}\",Tile:\"Mountain/{Surface}\",Match:\"\
			 exact\",Provider:\"Passthrough\",State:\"ProductTile\""
			))
		),

		"{SurfacesText}"
	);

	let OverrideText = std::fs::read_to_string(
		Mountain
			.join("Configuration")
			.join("Override")
			.join("Water")
			.join("Surfaces.rs"),
	)
	.expect("override surfaces");

	assert!(
		crate::Support::Text::Squash::Fn(&OverrideText).contains(
			&crate::Support::Text::Squash::Fn(&format!(
				"Row{{Surface:\"{Surface}\",Tile:\"Mountain/{Surface}\",Match:\"\
			 exact\",Provider:\"Native\",State:\"Override\""
			))
		),

		"{OverrideText}"
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
