//! # Emit::Test::Support::Fixture::Fixture_Routes: The fixture route rows used by emission and determinism tests
//!
//! ## Contract
//!
//! - Leaf `Support::Fixture::Fixture_Routes` of `Emit::Test`; the parent router
//!   contract applies.

/// The fixture route rows used by emission and determinism tests.
pub(crate) fn Fn() -> Vec<Value> {

	vec![
		crate::Support::Fixture::Route_Row::Fn(
			"R2",

			"Route",

			"Valid",

			"ProductTile",

			"Tauri webview + vanilla Node server; verified HTTP 200",

			"Route-Matrix-2026-12-18.md §2 R2",
		),

		crate::Support::Fixture::Route_Row::Fn(
			"R4",

			"Route",

			"Gate",

			"Classified",

			"Static workbench no extension host; route branch not wired",

			"Route-Matrix-2026-12-18.md §2 R4",
		),

		crate::Support::Fixture::Route_Row::Fn(
			"Combination/Tauri-Static-CocoonNode-TauriIPC",

			"Combination",

			"Valid",

			"DriverCandidate",

			"valid combination",

			"Route-Matrix-2026-12-18.md §4",
		),

		crate::Support::Fixture::Route_Row::Fn(
			"Combination/Electron-Static-CocoonNode-TauriIPC",

			"Combination",

			"Invalid",

			"Classified",

			"Invalid_Route: Shell=Electron: Workbench=Static cannot use Shell=Electron",

			"Route-Matrix-2026-12-18.md §4",
		),

		crate::Support::Fixture::Route_Row::Fn(
			"Profile/debug",

			"Profile",

			"Valid",

			"DriverCandidate",

			"profile maps Sidecar",

			"Route-Matrix-2026-12-18.md §5",
		),

		crate::Support::Fixture::Route_Row::Fn(
			"Overlay/Bundled",

			"Overlay",

			"Valid",

			"DriverCandidate",

			"overlay maps Bundled",

			"Variants-2026-12-18.md §6",
		),
	]
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Emit::Route;
