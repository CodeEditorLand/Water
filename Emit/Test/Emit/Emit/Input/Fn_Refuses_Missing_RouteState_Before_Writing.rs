//! # Emit::Test::Emit::Input::Fn_Refuses_Missing_RouteState_Before_Writing: Checks the product gate refuses a missing `RouteState.json` before writing
//!
//! ## Contract
//!
//! - Leaf `Emit::Input::Fn_Refuses_Missing_RouteState_Before_Writing` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks the product gate refuses a missing `RouteState.json` before writing.
#[test]
fn Fn() {
	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(Surface, "exact")],
		Some(&[Surface]),
	);

	std::fs::remove_file(WaterDir.join("RouteState.json"))
		.expect("remove route state");

	let Error = Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(Error.contains("RouteState_Missing"), "unexpected error: {Error}");

	assert!(
		!crate::Support::Override::Generated::Fn(&Mountain).exists(),
		"nothing must be written without a RouteState ledger"
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
