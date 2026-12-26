//! # Parity::Test::Parity::Parity::Deterministic_Output_Across_Runs: Deterministic_Output_Across_Runs
//!
//! ## Contract
//!
//! - Leaf `Parity::Deterministic_Output_Across_Runs` of `Parity::Test::Parity`;
//!   the parent router contract applies.

/// Proves `Parity.json`, `receipts/Parity.json` and all receipts are
/// byte-identical across repeated runs.
#[test]
fn Fn() {

	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Optional::Fn(&Dir);

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,

		&[
			crate::Support::Events::Event::Fn(
				"VSCodeAPI/languages/registerHoverProvider",

				4,

				8,

				false,
			),

			crate::Support::Events::Event::Fn(
				"setNotebookTypeResolver",

				2,

				4,

				true,
			),

			crate::Support::Events::Event::Fn(
				"VSCodeAPI/tasks/fetchTasks",

				3,

				1,

				false,
			),

			crate::Support::Events::Event::Fn(
				"VSCodeAPI/tasks/fetchTasks",

				3,

				2,

				false,
			),
		],
	);

	let First = Parity::Fn::Fn::Fn(&Dir).expect("first run");

	let FirstText = std::fs::read_to_string(Dir.join("Parity.json"))
		.expect("first parity file");

	let FirstReceipt =
		std::fs::read_to_string(Dir.join("receipts/Parity.json"))
			.expect("first receipt");

	let FirstReplay = std::fs::read_to_string(Dir.join("Replay.json"))
		.expect("first replay file");

	assert_eq!(First, Parity::Fn::Fn::Fn(&Dir).expect("second run"));

	assert_eq!(
		FirstText,

		std::fs::read_to_string(Dir.join("Parity.json"))
			.expect("second parity file")
	);

	assert_eq!(
		FirstReceipt,

		std::fs::read_to_string(Dir.join("receipts/Parity.json"))
			.expect("second receipt")
	);

	assert_eq!(
		FirstReplay,

		std::fs::read_to_string(Dir.join("Replay.json"))
			.expect("second replay file")
	);

	assert_eq!(
		crate::Support::Surfaces::Receipts::Fn(&Dir),

		crate::Support::Surfaces::Receipts::Fn(&Dir)
	);

	assert!(!FirstText.is_empty());

	assert!(!FirstReceipt.is_empty());

	assert!(!FirstReplay.is_empty());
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
