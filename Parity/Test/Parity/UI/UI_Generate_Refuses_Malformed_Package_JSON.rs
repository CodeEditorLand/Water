//! # Parity::Test::Parity::UI::UI_Generate_Refuses_Malformed_Package_JSON: UI_Generate_Refuses_Malformed_Package_JSON
//!
//! ## Contract
//!
//! - Leaf `UI::UI_Generate_Refuses_Malformed_Package_JSON` of `Parity::Test::Parity`; the parent router contract applies.

/// Proves `Parity::UI::Generate::Fn` refuses a malformed extension package with a
/// path-prefixed error and writes no `UI.json`.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Repo = Root.path().join("Repo");

	let WaterDir = Root.path().join("Water");

	let Package = Repo.join("extensions/broken/package.json");

	std::fs::create_dir_all(Package.parent().expect("package parent"))
		.expect("create broken extension");

	std::fs::write(&Package, "{ not json").expect("write malformed package");

	let Error = Parity::UI::Generate::Fn(&Repo, &WaterDir)
		.expect_err("malformed package.json refused");

	assert!(
		Error.starts_with(&Package.display().to_string()),
		"error names the package path: {Error}"
	);

	assert!(
		!WaterDir.join("UI.json").exists(),
		"no UI.json is written on refusal"
	);
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use ::Parity::Parity;

use Hosted::JSON;

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;
