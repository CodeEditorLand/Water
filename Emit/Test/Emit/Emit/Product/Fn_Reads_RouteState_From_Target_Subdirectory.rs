//! # Emit::Test::Emit::Product::Fn_Reads_RouteState_From_Target_Subdirectory: Checks the ledger is also accepted at `<WaterDir>/Target/RouteState.json`
//!
//! ## Contract
//!
//! - Leaf `Emit::Product::Fn_Reads_RouteState_From_Target_Subdirectory` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks the ledger is also accepted at `<WaterDir>/Target/RouteState.json`.
#[test]
fn Fn() {
	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(Surface, "exact")],
		Some(&[Surface]),
	);

	let Target = WaterDir.join("Target");

	std::fs::create_dir_all(&Target).expect("create Target");

	std::fs::rename(
		WaterDir.join("RouteState.json"),
		Target.join("RouteState.json"),
	)
	.expect("move route state");

	assert_eq!(Emit::Fn(&Mountain, &WaterDir).expect("emit"), 5);

	assert!(
		crate::Support::Override::Generated::Fn(&Mountain)
			.join("Surfaces.rs")
			.is_file()
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
