//! # Parity::Test::Parity::Parity::Refuses_Wrong_Typed_Policy_And_Scenario_Ledgers: Refuses_Wrong_Typed_Policy_And_Scenario_Ledgers
//!
//! ## Contract
//!
//! - Leaf `Parity::Refuses_Wrong_Typed_Policy_And_Scenario_Ledgers` of
//!   `Parity::Test::Parity`; the parent router contract applies.

/// Proves a `Policy.json` without a `surfaces` array is refused by the parity
/// shortcuts and differential readers, and a generated `UI.json` without a
/// `scenarios` array is refused by the UI receipt instead of being treated as
/// an empty ledger.
#[test]
fn Fn() {

	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,

		&[crate::Support::Events::Event::Fn("completionProvider", 4, 8, false)],
	);

	std::fs::write(Dir.join("Policy.json"), r#"{"surfaces":"none"}"#)
		.expect("write wrong-typed Policy.json");

	let Error = Parity::Fn::Fn::Fn(&Dir).expect_err("bad policy");

	assert!(
		Error.contains("Policy.json") && Error.contains("`surfaces`"),

		"unexpected error: {Error}"
	);

	let Error = Parity::Differential::Fn::Fn(&Dir, &json!({}))
		.expect_err("bad policy in differential");

	assert!(
		Error.contains("Policy.json") && Error.contains("`surfaces`"),

		"unexpected error: {Error}"
	);

	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,

		&[crate::Support::Events::Event::Fn("completionProvider", 4, 8, false)],
	);

	std::fs::write(Dir.join("UI.json"), r#"{"scenarios":"none"}"#)
		.expect("write wrong-typed UI.json");

	let Error = Parity::UI::Fn::Fn(&Dir).expect_err("bad UI.json");

	assert!(
		Error.contains("UI.json") && Error.contains("`scenarios`"),

		"unexpected error: {Error}"
	);
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use Parity::Parity;

use Hosted::JSON;

use Schema::Schema::Shape::{
	Field::Struct as Field,
	Interface::Struct as Interface,
	Method::Struct as Method,
	Method_Param::Struct as Method_Param,
	Model::Struct as Model,
};
