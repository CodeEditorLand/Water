//! # Emit::Test::Cocoon::Output::Fn_Emits_Cocoon_MainContext_When_Sibling_Exists: Checks `Emit::Fn` writes the sibling `Cocoon/Configuration/Generated/` `MainContext.ts` when a Cocoon directory exists
//!
//! ## Contract
//!
//! - Leaf `Cocoon::Output::Fn_Emits_Cocoon_MainContext_When_Sibling_Exists` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks `Emit::Fn` writes the sibling `Cocoon/Configuration/Generated/`
/// `MainContext.ts` when a Cocoon directory exists.
#[test]
fn Fn() {

	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(Surface, "exact")],

		Some(&[Surface]),
	);

	let Cocoon = Root.path().join("Element/Cocoon");

	std::fs::create_dir_all(Cocoon.join("Configuration"))
		.expect("create Cocoon");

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

	Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit");

	let File = Cocoon.join("Configuration/Generated/MainContext.ts");

	let Text = std::fs::read_to_string(&File).expect("read MainContext");

	assert!(Text.contains("export const MAIN_CONTEXT_SHAPE_ROWS"));

	assert!(Text.contains("Shape: \"MainThreadCommandsShape\""));

	assert!(Text.contains("Shape: \"MainThreadLanguageModelToolsShape\""));

	assert!(Text.contains("Shape: \"MainThreadThemingShape\""));

	assert!(Text.contains("export const DIGEST ="));
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
