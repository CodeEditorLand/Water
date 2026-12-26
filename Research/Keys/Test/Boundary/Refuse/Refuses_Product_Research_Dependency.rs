//! # ResearchKeys::Test::Boundary::Refuse::Refuses_Product_Research_Dependency: Refuses_Product_Research_Dependency
//!
//! ## Contract
//!
//! - Leaf `Refuse::Refuses_Product_Research_Dependency` of
//!   `ResearchKeys::Test::Boundary`; the parent router contract applies.

/// Proves a product manifest dependency on `ResearchKeys` fails the gate.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Mountain = Root.path().join("Element").join("Mountain");

	std::fs::create_dir_all(Mountain.join("Configuration").join("Source"))
		.expect("create product dirs");

	std::fs::write(
		Mountain.join("Cargo.toml"),

		"[package]\nname = \"Mountain\"\n\n[dependencies]\nResearchKeys = { path = \"../Water/Research/Keys\" }\n",
	)
	.expect("write manifest");

	std::fs::write(
		Mountain.join("Configuration").join("Source").join("Library.rs"),

		"use ResearchKeys::Row;\n",
	)
	.expect("write source");

	let Error = Boundary::Check::Fn(Root.path()).expect_err("gate must fail");

	assert!(Error.starts_with("Boundary_Violation:"), "{Error}");

	assert!(Error.contains("ResearchKeys"), "{Error}");

	assert!(Error.contains("Element/Mountain/Cargo.toml"), "{Error}");

	assert!(
		Error.contains("Element/Mountain/Configuration/Source/Library.rs"),

		"{Error}"
	);
}

use std::path::PathBuf;

use ResearchKeys::Boundary;
