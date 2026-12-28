//! # Emit::Test::Emit::Tree::Fn_Merges_Override_Rows_Into_Surfaces: Checks override rows emit into the override mirror by `Surface`, stay sorted, and never rewrite generated rows
//!
//! ## Contract
//!
//! - Leaf `Emit::Tree::Fn_Merges_Override_Rows_Into_Surfaces` of `Emit::Test`;
//!   the parent router contract applies.

/// Checks override rows emit into the override mirror by `Surface`, stay
/// sorted, and never rewrite generated rows.
#[test]
fn Fn() {

	let First = "VSCodeAPI/window/showInformationMessage";

	let Second = "VSCodeAPI/window/showWarningMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(First, "exact")],

		Some(&[First, Second]),
	);

	crate::Support::Override::Write_Overrides::Fn(
		&WaterDir,

		&format!(
			"use crate::Generated::Index::Surfaces::Row;\npub const OVERRIDES:&[Row] \
			 = &[\n\tRow {{ Surface: \"{First}\", Provider: \"Native\", \
			 State: \"Override\" }},\n\tRow {{ Surface: \"{Second}\", Tile: \
			 \"Mountain/{Second}\", Match: \"exact\", Provider: \"Discard\", \
			 State: \"Override\" }},\n];\n"
		),
	);

	assert_eq!(
		Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit"),

		6,

		"one generated surface + contract + module + matrix + surfaces + \
		 override mirror"
	);

	let Out = crate::Support::Override::Generated::Fn(&Mountain);

	assert!(Out.join(format!("{First}.rs")).is_file());

	assert!(
		!Out.join(format!("{Second}.rs")).exists(),

		"an override-only surface is not emitted as a generated module"
	);

	let SurfacesText =
		std::fs::read_to_string(Out.join("Surfaces.rs")).expect("surfaces");

	let SurfacesFlat = crate::Support::Text::Squash::Fn(&SurfacesText);

	assert_eq!(
		SurfacesFlat
			.matches(&crate::Support::Text::Squash::Fn(&format!(
				"Surface:\"{First}\""
			)))
			.count(),

		1,

		"generated row must appear once: {SurfacesText}"
	);

	assert!(
		SurfacesFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			r#"Row{{Surface:"{First}",
			Tile:"Mountain/{First}",
			Match:"exact",
			Provider:"Passthrough",
			State:"ProductTile""#
		))),

		"{SurfacesText}"
	);

	assert!(
		!SurfacesFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Surface:\"{Second}\""
		))),

		"{SurfacesText}"
	);

	let OverrideOut =
		Mountain.join("Configuration").join("Override").join("Water");

	let OverrideText = std::fs::read_to_string(OverrideOut.join("Surfaces.rs"))
		.expect("override surfaces");

	let OverrideFlat = crate::Support::Text::Squash::Fn(&OverrideText);

	assert!(
		OverrideFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			r#"Row{{Surface:"{First}",
			Tile:"Mountain/{First}",
			Match:"exact",
			Provider:"Native",
			State:"Override""#
		))),

		"{OverrideText}"
	);

	assert!(
		OverrideFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Row{{Surface:\"{Second}\",Tile:\"Mountain/{Second}\",Match:\"\
			 exact\",Provider:\"Discard\",State:\"Override\""
		))),

		"{OverrideText}"
	);

	assert!(
		OverrideFlat
			.find(&crate::Support::Text::Squash::Fn(&format!(
				"Row{{Surface:\"{First}\""
			)))
			.expect("first row")
			< OverrideFlat
				.find(&crate::Support::Text::Squash::Fn(&format!(
					"Row{{Surface:\"{Second}\""
				)))
				.expect("second row"),

		"override rows must be sorted by Surface"
	);

	assert!(
		!OverrideOut.join("Overrides.rs").exists(),

		"row source is input, not a copied override module"
	);

	assert!(
		OverrideOut.join("Module.rs").is_file(),

		"the override index is always emitted with the mirror"
	);

	assert!(
		std::fs::read_to_string(OverrideOut.join("Module.rs"))
			.expect("override module")
			.contains("pub mod Surfaces;"),

		"the override index declares the mirror"
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
