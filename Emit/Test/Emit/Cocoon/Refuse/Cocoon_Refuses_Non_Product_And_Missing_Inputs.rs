//! # Emit::Test::Cocoon::Refuse::Cocoon_Refuses_Non_Product_And_Missing_Inputs: Checks the Cocoon emitter refuses non-product rows and missing/malformed inputs before writing
//!
//! ## Contract
//!
//! - Leaf `Cocoon::Refuse::Cocoon_Refuses_Non_Product_And_Missing_Inputs` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks the Cocoon emitter refuses non-product rows and missing/malformed
/// inputs before writing.
#[test]
fn Fn() {
	let Root = TempDir::new().expect("temp");

	let Cocoon = Root.path().join("Element/Cocoon");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&Cocoon).expect("create Cocoon");

	std::fs::create_dir_all(&WaterDir).expect("create Water");

	crate::Support::Cocoon::Write_Cocoon_Fixture::Fn(&WaterDir);

	let Route = WaterDir.join("RouteState.json");

	let Original = std::fs::read_to_string(&Route).expect("read route");

	std::fs::write(
		&Route,
		Original
			.replace("\"State\": \"ProductTile\"", "\"State\": \"Observed\""),
	)
	.expect("write mutated route");

	let Error = ::Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
		.expect_err("must refuse non-product");

	assert!(
		Error.contains("RouteState_Invalid:non_product:"),
		"unexpected error: {Error}"
	);

	assert!(!Cocoon.join("Configuration/Generated/MainContext.ts").exists());

	std::fs::write(&Route, &Original).expect("restore route");

	let Policy = WaterDir.join("Policy.json");

	let Original_Policy =
		std::fs::read_to_string(&Policy).expect("read policy");

	std::fs::write(
		&Policy,

		r#"{"surfaces":[{"Surface":"ExtHostRPC/MainThreadCommandsShape","Reason":"r","Witness":["w"],"Evidence":["e"]}]}"#,
	)
	.expect("write short policy");

	let Error = ::Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
		.expect_err("must refuse missing policy row");

	assert!(
		Error.contains(
			"Policy_Missing:ExtHostRPC/MainThreadLanguageModelToolsShape"
		),
		"unexpected error: {Error}"
	);

	std::fs::write(&Policy, &Original_Policy).expect("restore policy");

	let Protocol = WaterDir.join("Protocol.json");

	let Original_Protocol =
		std::fs::read_to_string(&Protocol).expect("read protocol");

	std::fs::remove_file(&Protocol).expect("remove protocol");

	let Error = ::Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
		.expect_err("must refuse missing protocol");

	assert!(Error.contains("Protocol_Missing"), "unexpected error: {Error}");

	std::fs::write(&Protocol, r#"{"proxyOrder":[]}"#)
		.expect("write bad protocol");

	let Error = ::Emit::Cocoon::Write_Cocoon::Fn(&Cocoon, &WaterDir)
		.expect_err("must refuse empty proxyOrder");

	assert!(
		Error.contains("Protocol_Invalid:empty_proxyOrder")
			|| Error.contains("Protocol_Invalid:shapeMethods"),
		"unexpected error: {Error}"
	);

	std::fs::write(&Protocol, &Original_Protocol).expect("restore protocol");
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
