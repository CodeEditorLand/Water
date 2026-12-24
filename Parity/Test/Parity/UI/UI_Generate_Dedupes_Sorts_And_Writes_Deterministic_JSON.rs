//! # Parity::Test::Parity::UI::UI_Generate_Dedupes_Sorts_And_Writes_Deterministic_JSON: UI_Generate_Dedupes_Sorts_And_Writes_Deterministic_JSON
//!
//! ## Contract
//!
//! - Leaf `UI::UI_Generate_Dedupes_Sorts_And_Writes_Deterministic_JSON` of `Parity::Test::Parity`; the parent router contract applies.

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

/// Proves `Parity::UI::Generate::Fn` walks sorted extension packages, dedupes and
/// sorts scenarios by `Id`, counts kinds, and writes byte-identical `UI.json`
/// across runs.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Repo = Root.path().join("Repo");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(Repo.join("extensions/alpha"))
		.expect("create alpha extension");

	std::fs::create_dir_all(Repo.join("extensions/beta"))
		.expect("create beta extension");

	std::fs::create_dir_all(Repo.join("extensions/empty"))
		.expect("create empty extension");

	JSON::Write::Fn(
		&Repo.join("extensions/beta/package.json"),
		&json!({
			"contributes": {
				"commands": [
					{ "command": "zeta.run", "title": "Zeta Run" },
					{ "command": "alpha.run", "title": "Beta Duplicate" }
				],
				"menus": {
					"view/title": [
						{ "command": "zeta.run", "when": "view == zeta" }
					]
				},
				"views": {
					"beta": [ { "id": "beta.view", "name": "Beta View" } ]
				}
			}
		}),
	)
	.expect("write beta package");

	JSON::Write::Fn(
		&Repo.join("extensions/alpha/package.json"),
		&json!({
			"contributes": {
				"commands": [
					{ "command": "alpha.run", "title": "Alpha Run" },
					{ "command": "alpha.run", "title": "Alpha Duplicate" },
					{ "command": "middle.run", "title": "Middle Run" }
				],
				"menus": {
					"editor/context": [
						{
							"command": "middle.run",
							"when": "resourceExtname == .ts"
						}
					]
				},
				"views": {
					"alpha": [ { "id": "alpha.view", "name": "Alpha View" } ]
				}
			}
		}),
	)
	.expect("write alpha package");

	let First =
		Parity::UI::Generate::Fn(&Repo, &WaterDir).expect("generate UI scenarios");

	assert_eq!(
		First,
		Parity::UI::Generate::Fn(&Repo, &WaterDir)
			.expect("regenerate UI scenarios"),
		"UI generation value is deterministic"
	);

	assert_eq!(
		std::fs::read(WaterDir.join("UI.json")).expect("read UI.json"),
		std::fs::read(WaterDir.join("UI.json")).expect("reread UI.json"),
		"UI.json bytes are deterministic"
	);

	assert_eq!(crate::Support::Text::Count::Fn(&First, "commands"), Some(3));

	assert_eq!(crate::Support::Text::Count::Fn(&First, "menus"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&First, "views"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&First, "scenarios"), Some(7));

	let Scenarios = First
		.get("scenarios")
		.and_then(Value::as_array)
		.expect("scenarios array");

	let IDs:Vec<&str> = Scenarios
		.iter()
		.map(|Item| Item.get("Id").and_then(Value::as_str).expect("id"))
		.collect();

	assert_eq!(
		IDs,
		vec![
			"command:alpha.run",
			"command:middle.run",
			"command:zeta.run",
			"menu:editor/context:middle.run",
			"menu:view/title:zeta.run",
			"view:alpha:alpha.view",
			"view:beta:beta.view",
		]
	);

	assert_eq!(
		Scenarios[0].get("Title").and_then(Value::as_str),
		Some("Alpha Run"),
		"alphabetically first package wins a duplicate Id"
	);

	let Source = First.get("source").and_then(Value::as_str).expect("source");

	assert!(
		Source.ends_with("extensions"),
		"source names the extensions directory: {Source}"
	);
}
