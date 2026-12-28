//! # Emit::Test::Emit::Override::Fn_Removed_Shortcuts_Revert_Rows_To_Passthrough: Checks that removing `Shortcuts.json` reverts rows to `Passthrough` and clears the `NATIVE` table on the next emit
//!
//! ## Contract
//!
//! - Leaf `Emit::Override::Fn_Removed_Shortcuts_Revert_Rows_To_Passthrough` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks that removing `Shortcuts.json` reverts rows to `Passthrough` and
/// clears the `NATIVE` table on the next emit.
#[test]
fn Fn() {

	let A = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(A, "exact")],

		Some(&[A]),
	);

	crate::Support::Override::Write_Shortcuts::Fn(
		&WaterDir,

		&format!(
			r#"{{
  "counts": {{ "entries": 1, "proposed": 1 }},
  "shortcuts": [
    {{
      "Entries": [{{ "Args": "a", "Result": "r" }}],
      "Kind": "pure",
      "Provider": "Native",
      "Surface": "{A}"
    }}
  ]
}}"#
		),
	);

	Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit with shortcut");

	let Out = crate::Support::Override::Generated::Fn(&Mountain);

	assert!(
		crate::Support::Text::Squash::Fn(
			&std::fs::read_to_string(Out.join("Surfaces.rs"))
				.expect("surfaces")
		)
		.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Handler{{Surface:\"{A}\",Kind:\"pure\",Args:\"a\",Result:\"r\",}}"
		)))
	);

	std::fs::remove_file(WaterDir.join("Shortcuts.json"))
		.expect("remove shortcuts");

	Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit without shortcut");

	let After =
		std::fs::read_to_string(Out.join("Surfaces.rs")).expect("surfaces");

	let AfterFlat = crate::Support::Text::Squash::Fn(&After);

	assert!(
		AfterFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Row{{Surface:\"{A}\",Tile:\"Mountain/{A}\",Match:\"exact\",\
			 Provider:\"Passthrough\",State:\"ProductTile\""
		))),

		"{After}"
	);

	assert!(
		!AfterFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Handler{{Surface:\"{A}\""
		))),

		"removed shortcut must clear Native handler rows: {After}"
	);

	assert!(AfterFlat.contains("pubconstNATIVE:&[Handler]=&[];"), "{After}");

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
