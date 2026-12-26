//! # ResearchKeys::Test::Boundary::Refuse::Refuses_Product_Keys_Artifact: Refuses_Product_Keys_Artifact
//!
//! ## Contract
//!
//! - Leaf `Refuse::Refuses_Product_Keys_Artifact` of
//!   `ResearchKeys::Test::Boundary`; the parent router contract applies.

/// Proves a `Keys.json` artifact under product `Generated` fails the gate.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Generated = Root
		.path()
		.join("Element")
		.join("Sky")
		.join("Configuration")
		.join("Generated");

	std::fs::create_dir_all(&Generated).expect("create generated dir");

	std::fs::write(Generated.join("Keys.json"), "[]").expect("write artifact");

	let Error = Boundary::Check::Fn(Root.path()).expect_err("gate must fail");

	assert!(Error.starts_with("Boundary_Violation:"), "{Error}");

	assert!(
		Error.contains("Element/Sky/Configuration/Generated/Keys.json"),

		"{Error}"
	);
}

use std::path::PathBuf;

use ResearchKeys::Boundary;
