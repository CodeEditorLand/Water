//! # Emit::Test::Emit::Override::Fn_Override_Precedence_Wins_Over_Shortcuts: Checks that shortcut promotion stays in the generated table while authored overrides land in the override mirror, and an
//!
//! ## Contract
//!
//! - Leaf `Emit::Override::Fn_Override_Precedence_Wins_Over_Shortcuts` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks that shortcut promotion stays in the generated table while authored
/// overrides land in the override mirror, and an override without a `Provider`
/// inherits the shortcut `Native`.
#[test]
fn Fn() {

	let A = "VSCodeAPI/window/showInformationMessage";

	let B = "VSCodeAPI/window/showWarningMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[
			crate::Support::Fixture::Row::Fn(A, "exact"),

			crate::Support::Fixture::Row::Fn(B, "exact"),
		],

		Some(&[A, B]),
	);

	crate::Support::Override::Write_Shortcuts::Fn(
		&WaterDir,

		&format!(
			r#"{{
  "counts": {{ "entries": 2, "proposed": 2 }},
  "shortcuts": [
    {{
      "Entries": [{{ "Args": "a", "Result": "r" }}],
      "Kind": "pure",
      "Provider": "Native",
      "Surface": "{A}"
    }},
    {{
      "Entries": [{{ "Args": "b", "Result": "s" }}],
      "Kind": "pure",
      "Provider": "Native",
      "Surface": "{B}"
    }}
  ]
}}"#
		),
	);

	crate::Support::Override::Write_Overrides::Fn(
		&WaterDir,

		&format!(
			"pub const OVERRIDES:&[Row] = &[\nRow {{ Surface: \"{A}\", \
			 Provider: \"Discard\", State: \"Override\" }},\nRow {{ Surface: \
			 \"{B}\", State: \"Override\" }},\n];\n"
		),
	);

	Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit");

	let SurfacesText = std::fs::read_to_string(
		crate::Support::Override::Generated::Fn(&Mountain).join("Surfaces.rs"),
	)
	.expect("surfaces");

	let SurfacesFlat = crate::Support::Text::Squash::Fn(&SurfacesText);

	assert!(
		SurfacesFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Row{{Surface:\"{A}\",Tile:\"Mountain/{A}\",Match:\"exact\",\
			 Provider:\"Native\",State:\"ProductTile\""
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

	assert!(
		SurfacesFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Handler{{Surface:\"{A}\",Kind:\"pure\",Args:\"a\",Result:\"r\",}}"
		))),

		"shortcut promotion keeps the Native handler: {SurfacesText}"
	);

	assert!(
		SurfacesFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Handler{{Surface:\"{B}\",Kind:\"pure\",Args:\"b\",Result:\"s\",}}"
		))),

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

	let OverrideFlat = crate::Support::Text::Squash::Fn(&OverrideText);

	assert!(
		OverrideFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Row{{Surface:\"{A}\",Tile:\"Mountain/{A}\",Match:\"exact\",\
			 Provider:\"Discard\",State:\"Override\""
		))),

		"{OverrideText}"
	);

	assert!(
		OverrideFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Row{{Surface:\"{B}\",Tile:\"Mountain/{B}\",Match:\"exact\",\
			 Provider:\"Native\",State:\"Override\""
		))),

		"{OverrideText}"
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
