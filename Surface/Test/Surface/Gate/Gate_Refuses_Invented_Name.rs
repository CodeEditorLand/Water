//! # Surface::Test::Surface::Gate::Gate_Refuses_Invented_Name: Gate_Refuses_Invented_Name
//!
//! ## Contract
//!
//! - Leaf `Gate::Gate_Refuses_Invented_Name` of `Surface::Test::Surface`; the parent router contract applies.

/// Asserts the naming gate passes valid schema names and refuses an invented
/// key, method and artifact name.
#[test]
fn Fn() {
	let Model = crate::Support::Real_Model::Fn();

	let Dir = tempfile::tempdir().expect("temp dir");

	Fixture::Fn(&Model, Dir.path()).expect("schema fixture generated");

	let Generated = Schema::Parse::Fn(
		&Dir.path().join("languageFeatures.ts"),
		&Dir.path().join("extHost.api.impl.ts"),
	)
	.expect("generated fixture schema parses");

	assert_eq!(Generated, Model);

	let mut Map = BBTreeMap::new();

	Map.insert(
		"hoverProvider".to_string(),
		"VSCodeAPI/languages/registerHoverProvider".to_string(),
	);

	Surface::Gate::Fn(&Map, &Generated, "ILanguageFeaturesService")
		.expect("valid schema names pass");

	let mut Bad = Map.clone();

	Bad.insert(
		"inventedProvider".to_string(),
		"VSCodeAPI/languages/registerInventedProvider".to_string(),
	);

	let Error = Surface::Gate::Fn(&Bad, &Generated, "ILanguageFeaturesService")
		.expect_err("invented names must be refused");

	assert!(Error.contains("Naming gate refused"), "{Error}");

	assert!(Error.contains("inventedProvider"), "{Error}");

	assert!(Error.contains("registerInventedProvider"), "{Error}");

	let Error = Surface::Gate::Fn(&Map, &Generated, "FeatureSurface")
		.expect_err("invented artifact name must be refused");

	assert!(Error.contains("FeatureSurface"), "{Error}");
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use tempfile::TempDir;

use ::Schema::Fixture;

use ::Schema::Schema;

use ::Schema::Schema::Shape::Model::Struct as Model;

use Hosted::JSON;

use ::Surface::Surface;
