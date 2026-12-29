//! # Emit::Test::SurfaceTree::Fn_Emits_No_Shared_Surface_Tree: Checks `Emit::Fn` emits no shared TypeScript surface tree: `SurfaceTree::Elements::Fn()` is empty, so neither Wind nor other
//!
//! ## Contract
//!
//! - Leaf `SurfaceTree::Fn_Emits_No_Shared_Surface_Tree` of `Emit::Test`; the
//!   parent router contract applies.

/// Checks `Emit::Fn` emits no shared TypeScript surface tree:
/// `SurfaceTree::Elements::Fn()` is empty, so neither Wind nor other Elements
/// receive a generated `SurfaceTable.ts`/`Module.ts`; Cocoon's typed
/// `MainContext.ts` is no longer Water-emitted (Maintain Codegen
/// MainThreadProtocol owns the Cocoon protocol table).
#[test]
fn Fn() {
	let Surface = "VSCodeAPI/languages/registerHoverProvider";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(Surface, "exact")],
		Some(&[Surface]),
	);

	std::fs::write(WaterDir.join("SurfaceTable.json"), format!(
		r#"{{"surfaces":[{{"declared":true,"id":"{Surface}","kind":"callable","name":"registerHoverProvider","namespace":"VSCodeAPI/languages","observed":true,"surface":"{Surface}"}}]}}"#
	))
		.expect("write surface table");

	let Wind = Root.path().join("Element/Wind");

	std::fs::create_dir_all(Wind.join("Configuration/Source"))
		.expect("create Wind");

	for Element in ["Cocoon", "Common", "Sky", "Worker"] {
		std::fs::create_dir_all(
			Root.path().join("Element").join(Element).join("Source"),
		)
		.expect("create Element");
	}

	crate::Support::Cocoon::Write_Cocoon_Fixture::Fn(&WaterDir);

	crate::Support::Cocoon::Write_Cocoon_RouteState::Fn(
		&WaterDir,
		&[
			Surface.to_string(),
			"ExtHostRPC/MainThreadCommandsShape".to_string(),
			"ExtHostRPC/MainThreadLanguageModelToolsShape".to_string(),
			"ExtHostRPC/MainThreadThemingShape".to_string(),
		],
	);

	assert!(
		Emit::SurfaceTree::Elements::Fn().is_empty(),
		"no Element consumes the shared SurfaceTree at HEAD"
	);

	Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit");

	let WindGenerated = Wind.join("Configuration/Generated");

	assert!(
		!WindGenerated.join("SurfaceTable.ts").exists(),
		"Wind must not receive the shared SurfaceTable.ts"
	);

	assert!(
		!WindGenerated.join("Module.ts").exists(),
		"Wind must not receive the shared Module.ts"
	);

	let CocoonGenerated =
		Root.path().join("Element/Cocoon/Configuration/Generated");

	assert!(
		!CocoonGenerated.join("MainContext.ts").exists(),
		"Cocoon MainContext.ts is no longer Water-emitted"
	);

	assert!(
		!CocoonGenerated.join("SurfaceTable.ts").exists(),
		"Cocoon must not receive the shared SurfaceTable.ts"
	);

	let Others:&[&str] = &["Common", "Sky", "Worker"];

	for Element in Others {
		let Generated = Root
			.path()
			.join("Element")
			.join(Element)
			.join("Configuration/Generated");

		assert!(
			!Generated.join("SurfaceTable.ts").exists(),
			"{Element} must not receive a duplicate SurfaceTable.ts"
		);

		assert!(
			!Generated.join("Module.ts").exists(),
			"{Element} must not receive a duplicate Module.ts"
		);
	}
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use Emit::Write;
