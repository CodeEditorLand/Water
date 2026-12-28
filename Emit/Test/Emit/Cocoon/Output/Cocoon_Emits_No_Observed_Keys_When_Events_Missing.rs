//! # Emit::Test::Cocoon::Output::Cocoon_Emits_No_Observed_Keys_When_Events_Missing: Checks the Cocoon emitter treats a missing `Harness/Events.json` as no observations and emits no observed method keys
//!
//! ## Contract
//!
//! - Leaf `Cocoon::Output::Cocoon_Emits_No_Observed_Keys_When_Events_Missing`
//!   of `Emit::Test`; the parent router contract applies.

/// Checks the Cocoon emitter treats a missing `Harness/Events.json` as no
/// observations: `MAIN_CONTEXT_OBSERVED` is empty and the digest is still
/// emitted (method rows are derived from `MainThreadProtocol.ts` in Cocoon).
#[test]
fn Fn() {

	let Root = TempDir::new().expect("temp");

	let Cocoon = Root.path().join("Element/Cocoon");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&Cocoon).expect("create Cocoon");

	std::fs::create_dir_all(&WaterDir).expect("create Water");

	crate::Support::Cocoon::Write_Cocoon_Fixture::Fn(&WaterDir);

	std::fs::remove_file(WaterDir.join("Harness/Events.json"))
		.expect("remove events");

	assert_eq!(
		Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
			.expect("emit cocoon"),

		1
	);

	let Text = std::fs::read_to_string(
		Cocoon.join("Configuration/Generated/MainContext.ts"),
	)
	.expect("read MainContext");

	for Marker in [
		"export const MAIN_CONTEXT_OBSERVED =",

		"export const DIGEST =",

		"Shape: \"MainThreadCommandsShape\"",

		"Shape: \"MainThreadLanguageModelToolsShape\"",

		"Shape: \"MainThreadThemingShape\"",
	] {
		assert!(Text.contains(Marker), "missing {Marker} in:\n{Text}");
	}

	assert!(
		!Text
			.contains("\"ExtHostRPC/MainThreadCommandsShape/$executeCommand\""),

		"missing Events.json must not produce observed keys"
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
