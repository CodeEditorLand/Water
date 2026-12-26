//! # Emit::Test::SurfaceTree::Write_Element_Refuses_Malformed_Typed_Tables: Checks malformed optional table artifacts refuse before any Wind file is written
//!
//! ## Contract
//!
//! - Leaf `SurfaceTree::Write_Element_Refuses_Malformed_Typed_Tables` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks malformed optional table artifacts refuse before any Wind file is
/// written.
#[test]
fn Fn() {

	let Surface = "VSCodeAPI/languages/registerHoverProvider";

	let (Root, _Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(Surface, "exact")],

		Some(&[Surface]),
	);

	let Wind = Root.path().join("Element/Wind");

	std::fs::create_dir_all(Wind.join("Configuration/Source"))
		.expect("create Wind");

	std::fs::write(
		WaterDir.join("SurfaceTable.json"),

		format!(
			r#"{{"surfaces":[{{"declared":true,"id":"{Surface}","kind":"callable","name":"registerHoverProvider","namespace":"VSCodeAPI/languages","observed":true,"surface":"{Surface}"}}]}}"#
		),
	)
	.expect("write surface table");

	for (File, Text, Expected) in [
		(
			"Policy.json",

			r#"{"surfaces":[{"Surface":"x","Effect":"Wrong","Strategy":"Fuzz","Skip":false,"Channel":""}]}"#,

			"Policy_Invalid:effect:Wrong",
		),

		(
			"Shortcuts.json",

			r#"{"shortcuts":[{"Surface":"x","Provider":"Native","Kind":"wrong","Entries":[]}]}"#,

			"Shortcuts_Invalid:kind:wrong",
		),

		(
			"UI.json",

			r#"{"scenarios":[{"Id":"x","Kind":"wrong","Command":"x"}]}"#,

			"UI_Invalid:kind:wrong",
		),

		(
			"Protocol.json",

			r#"{"shapeMethods":[]}"#,

			"Protocol_Invalid:shapeMethods",
		),
	] {
		for Each in
			["Policy.json", "Shortcuts.json", "UI.json", "Protocol.json"]
		{
			let _ = std::fs::remove_file(WaterDir.join(Each));
		}

		std::fs::write(WaterDir.join(File), Text).expect("write bad table");

		let Error =
			Emit::SurfaceTree::Write_Element::Fn(&Wind, &WaterDir, "Wind")
				.expect_err("must refuse");

		assert!(Error.contains(Expected), "{File}: unexpected error: {Error}");

		assert!(
			!Wind.join("Configuration/Generated/SurfaceTable.ts").exists(),

			"{File}: nothing must be written when a table is malformed"
		);
	}
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
