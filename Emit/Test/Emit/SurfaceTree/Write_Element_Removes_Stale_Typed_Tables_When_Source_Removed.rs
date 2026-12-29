//! # Emit::Test::SurfaceTree::Write_Element_Removes_Stale_Typed_Tables_When_Source_Removed: Checks removing a ledger source removes its stale typed table and stops re-exporting it from `Module.ts` for `SurfaceTre
//!
//! ## Contract
//!
//! - Leaf `SurfaceTree::Write_Element_Removes_Stale_Typed_Tables_When_Source_Removed` of `Emit::Test`; the parent router contract applies.

/// Checks removing a ledger source removes its stale typed table and stops
/// re-exporting it from `Module.ts` for `SurfaceTree::Write_Element::Fn`.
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

	std::fs::write(
		WaterDir.join("Policy.json"),

		format!(
			r#"{{"surfaces":[{{"Surface":"{Surface}","Effect":"Pure","Strategy":"Fuzz","Skip":false,"Channel":""}}]}}"#
		),
	)
	.expect("write policy");

	Emit::SurfaceTree::Write_Element::Fn(&Wind, &WaterDir, "Wind")
		.expect("emit");

	let Out = Wind.join("Configuration/Generated");

	assert!(Out.join("Policy.ts").is_file(), "Policy.ts must be emitted");

	std::fs::remove_file(WaterDir.join("Policy.json")).expect("remove policy");

	Emit::SurfaceTree::Write_Element::Fn(&Wind, &WaterDir, "Wind")
		.expect("re-emit without policy");

	assert!(!Out.join("Policy.ts").exists(), "stale Policy.ts must be removed");

	let Module =
		std::fs::read_to_string(Out.join("Module.ts")).expect("read module");

	assert!(
		!Module.contains("Policy.js"),
		"Module.ts must stop exporting Policy.js: {Module}"
	);

	let Files = crate::Support::State::Files(Root.path(), "Wind");

	assert!(
		!Files.iter().any(|Each| Each == "Policy.ts"),
		"typed emit state must drop Policy.ts: {Files:?}"
	);

	assert!(
		Files.iter().any(|Each| Each == "SurfaceTable.ts"),
		"{Files:?}"
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use Emit::Write;
