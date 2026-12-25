//! # Emit::Test::Cocoon::Output::Cocoon_Emits_Relay_When_Events_Missing: Checks the Cocoon emitter treats a missing `Harness/Events.json` as no observations: every declared method is still emit
//!
//! ## Contract
//!
//! - Leaf `Cocoon::Output::Cocoon_Emits_Relay_When_Events_Missing` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks the Cocoon emitter treats a missing `Harness/Events.json` as no
/// observations: every declared method is still emitted as `Relay` with
/// `Rest:extHost.protocol:` evidence.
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
		::Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
			.expect("emit cocoon"),
		1
	);

	let Text = std::fs::read_to_string(
		Cocoon.join("Configuration/Generated/MainContext.ts"),
	)
	.expect("read MainContext");

	for Marker in [
		"export const RELAY_COUNT = 4;",
		"export const UPSTREAM_COUNT = 0;",
		"Rest:extHost.protocol:ExtHostRPC/MainThreadCommandsShape/$executeCommand",
		"Rest:extHost.protocol:ExtHostRPC/MainThreadLanguageModelToolsShape/$getTools",
		"Rest:extHost.protocol:ExtHostRPC/MainThreadCommandsShape/$getCommands",
		"Rest:extHost.protocol:ExtHostRPC/MainThreadCommandsShape/$registerCommand",
	] {
		assert!(Text.contains(Marker), "missing {Marker} in:\n{Text}");
	}

	assert!(
		!Text.contains("observed:Harness/Events.json:"),
		"missing Events.json must not produce observed evidence"
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
