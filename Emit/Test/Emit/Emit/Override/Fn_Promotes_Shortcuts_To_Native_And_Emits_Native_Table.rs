//! # Emit::Test::Emit::Override::Fn_Promotes_Shortcuts_To_Native_And_Emits_Native_Table: Checks that `Shortcuts.json` promotes matching rows to `Native`, emits the sorted `NATIVE` handler table, ignores non-ma
//!
//! ## Contract
//!
//! - Leaf `Emit::Override::Fn_Promotes_Shortcuts_To_Native_And_Emits_Native_Table` of `Emit::Test`; the parent router contract applies.

/// Checks that `Shortcuts.json` promotes matching rows to `Native`, emits the
/// sorted `NATIVE` handler table, ignores non-matching surfaces and keeps the
/// generated tree compilable.
#[test]
fn Fn() {

	let A = "VSCodeAPI/window/showInformationMessage";

	let B = "VSCodeAPI/window/showWarningMessage";

	let C = "VSCodeAPI/window/showErrorMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[
			crate::Support::Fixture::Row::Fn(A, "exact"),

			crate::Support::Fixture::Row::Fn(B, "exact"),
		],

		Some(&[A, B, C]),
	);

	crate::Support::Override::Write_Shortcuts::Fn(
		&WaterDir,

		&format!(
			r#"{{
  "counts": {{ "entries": 2, "proposed": 2 }},
  "shortcuts": [
    {{
      "Entries": [
        {{ "Args": "[\"z\"]", "Result": "last" }},
        {{ "Args": "[\"a\"]", "Result": "first" }}
      ],
      "Kind": "pure",
      "Provider": "Native",
      "Surface": "{B}"
    }},
    {{
      "Entries": [
        {{ "Args": "[]", "Result": "null" }}
      ],
      "Kind": "handler",
      "Provider": "Native",
      "Surface": "{C}"
    }}
  ]
}}"#
		),
	);

	assert_eq!(
		Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit"),

		6,

		"two surfaces + contract + module + matrix"
	);

	let Out = crate::Support::Override::Generated::Fn(&Mountain);

	let SurfacesText =
		std::fs::read_to_string(Out.join("Surfaces.rs")).expect("surfaces");

	let SurfacesFlat = crate::Support::Text::Squash::Fn(&SurfacesText);

	assert!(
		SurfacesFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Row{{Surface:\"{A}\",Tile:\"Mountain/{A}\",Match:\"exact\",\
			 Provider:\"Passthrough\",State:\"ProductTile\""
		))),

		"{SurfacesText}"
	);

	assert!(
		SurfacesFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Row{{Surface:\"{B}\",Tile:\"Mountain/{B}\",Match:\"exact\",\
			 Provider:\"Native\",State:\"ProductTile\""
		))),

		"{SurfacesText}"
	);

	assert!(SurfacesFlat.contains("pubstructHandler"), "{SurfacesText}");

	assert!(
		SurfacesFlat.contains("pubconstNATIVE:&[Handler]=&["),

		"{SurfacesText}"
	);

	assert!(
		SurfacesFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Handler{{Surface:\"{B}\",Kind:\"pure\",Args:\"[\\\"a\\\"]\",\
			 Result:\"first\",}}"
		))),

		"{SurfacesText}"
	);

	assert!(
		SurfacesFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Handler{{Surface:\"{B}\",Kind:\"pure\",Args:\"[\\\"z\\\"]\",\
			 Result:\"last\",}}"
		))),

		"{SurfacesText}"
	);

	assert!(
		SurfacesFlat
			.find(&crate::Support::Text::Squash::Fn(&format!(
				"Handler{{Surface:\"{B}\",Kind:\"pure\",Args:\"[\\\"a\\\"]\""
			)))
			.expect("first handler")
			< SurfacesFlat
				.find(&crate::Support::Text::Squash::Fn(&format!(
					"Handler{{Surface:\"{B}\",Kind:\"pure\",Args:\"[\\\"z\\\"]\""
				)))
				.expect("last handler"),

		"handler rows must sort by Args"
	);

	assert!(
		!SurfacesFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Row{{Surface:\"{C}\""
		))),

		"shortcut surface absent from the map must not add a row: \
		 {SurfacesText}"
	);

	assert!(
		!SurfacesFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Handler{{Surface:\"{C}\""
		))),

		"shortcut surface absent from the map must not add a handler: \
		 {SurfacesText}"
	);

	let Rlib = Root.path().join("libGenerated.rlib");

	let Output = std::process::Command::new("rustc")
		.args([
			"--edition",

			"2024",

			"--crate-type",

			"lib",

			"--crate-name",

			"Generated",
		])
		.arg("-o")
		.arg(&Rlib)
		.arg(Out.join("Module.rs"))
		.output()
		.expect("run rustc");

	assert!(
		Output.status.success(),

		"generated tree with Native handlers must compile:\n{}",

		String::from_utf8_lossy(&Output.stderr)
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
