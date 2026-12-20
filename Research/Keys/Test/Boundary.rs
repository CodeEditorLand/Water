//! # ResearchKeys::Test::Boundary: product/driver separation gate tests
//!
//! ## Contract
//!
//! - `Product_Planes_Are_Separated`: proves the real Land product crates do not
//!   depend on or import `Research/Keys`/`Keys.json`/`Keys.rs` and that the
//!   research fixture lives only under `Element/Water/Research/Keys`.
//! - `Refuses_Product_Research_Dependency`: proves the gate fails on a product
//!   manifest that depends on `ResearchKeys`.
//! - `Refuses_Product_Keys_Artifact`: proves the gate fails when `Keys.json`
//!   appears under product `Configuration/Generated`.
//!
//! ## Limits
//!
//! - Synthetic violation tests use a minimal temporary `Land/Element` tree.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

use std::path::PathBuf;

use ResearchKeys::Boundary;

/// The Land workspace root from this research crate.
fn Land_Root() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}

/// Proves the real product planes are separated from research keys.
#[test]
fn Product_Planes_Are_Separated() {
	let Report = Boundary::Check(&Land_Root()).expect("boundary gate must pass");

	for Name in [
		"Mountain",
		"Wind",
		"Sky",
		"Cocoon",
		"Worker",
		"Common",
		"Air",
	] {
		assert!(
			Report.ProductCrates.iter().any(|Each| Each == Name),
			"product crate {Name} must be scanned"
		);
	}

	assert_eq!(Report.ProductCrates.len(), 15);
	assert!(Report.Manifests > 0);
	assert!(Report.Sources > 0);

	assert_eq!(
		Report.ResearchArtifacts,
		vec![
			"Element/Water/Research/Keys/Keys.json".to_owned(),
			"Element/Water/Research/Keys/Keys.rs".to_owned(),
		]
	);

	assert!(
		Report
			.ResearchArtifacts
			.iter()
			.all(|Each| Each.starts_with("Element/Water/Research/Keys/")),
		"research artifacts must stay under Research/Keys"
	);
}

/// Proves a product manifest dependency on `ResearchKeys` fails the gate.
#[test]
fn Refuses_Product_Research_Dependency() {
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
		Mountain
			.join("Configuration")
			.join("Source")
			.join("Library.rs"),
		"use ResearchKeys::Row;\n",
	)
	.expect("write source");

	let Error = Boundary::Check(Root.path()).expect_err("gate must fail");

	assert!(Error.starts_with("Boundary_Violation:"), "{Error}");

	assert!(Error.contains("ResearchKeys"), "{Error}");

	assert!(Error.contains("Element/Mountain/Cargo.toml"), "{Error}");

	assert!(Error.contains("Element/Mountain/Configuration/Source/Library.rs"), "{Error}");
}

/// Proves a `Keys.json` artifact under product `Generated` fails the gate.
#[test]
fn Refuses_Product_Keys_Artifact() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Generated = Root
		.path()
		.join("Element")
		.join("Sky")
		.join("Configuration")
		.join("Generated");

	std::fs::create_dir_all(&Generated).expect("create generated dir");

	std::fs::write(Generated.join("Keys.json"), "[]").expect("write artifact");

	let Error = Boundary::Check(Root.path()).expect_err("gate must fail");

	assert!(Error.starts_with("Boundary_Violation:"), "{Error}");

	assert!(
		Error.contains("Element/Sky/Configuration/Generated/Keys.json"),
		"{Error}"
	);
}
