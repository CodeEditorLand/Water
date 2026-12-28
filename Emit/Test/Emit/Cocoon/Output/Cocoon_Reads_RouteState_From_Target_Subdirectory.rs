//! # Emit::Test::Cocoon::Output::Cocoon_Reads_RouteState_From_Target_Subdirectory: Checks the Cocoon emitter reads `RouteState.json` from the `Target` subdirectory when the direct ledger is absent
//!
//! ## Contract
//!
//! - Leaf `Cocoon::Output::Cocoon_Reads_RouteState_From_Target_Subdirectory` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks the Cocoon emitter reads `RouteState.json` from the `Target`
/// subdirectory when the direct ledger is absent.
#[test]
fn Fn() {

	let Root = TempDir::new().expect("temp");

	let Cocoon = Root.path().join("Element/Cocoon");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&Cocoon).expect("create Cocoon");

	std::fs::create_dir_all(WaterDir.join("Target")).expect("create Target");

	crate::Support::Cocoon::Write_Cocoon_Fixture::Fn(&WaterDir);

	let Target = WaterDir.join("Target/RouteState.json");

	std::fs::rename(&WaterDir.join("RouteState.json"), &Target)
		.expect("move route state");

	assert_eq!(
		Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
			.expect("emit cocoon from Target"),

		1
	);

	let Text = std::fs::read_to_string(
		Cocoon.join("Configuration/Generated/MainContext.ts"),
	)
	.expect("read MainContext");

	assert!(Text.contains("export const MAIN_CONTEXT_SHAPE_ROWS"));

	assert!(Text.contains("Shape: \"MainThreadCommandsShape\""));

	assert!(Text.contains("Shape: \"MainThreadLanguageModelToolsShape\""));

	assert!(Text.contains("Shape: \"MainThreadThemingShape\""));

	assert!(Text.contains("export const DIGEST ="));
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
