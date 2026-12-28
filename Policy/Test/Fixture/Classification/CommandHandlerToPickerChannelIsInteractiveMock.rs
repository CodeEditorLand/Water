//! # Policy::Test::Fixture::Classification::CommandHandlerToPickerChannelIsInteractiveMock: CommandHandlerToPickerChannelIsInteractiveMock
//!
//! ## Contract
//!
//! - Leaf `Classification::CommandHandlerToPickerChannelIsInteractiveMock` of
//!   `Policy::Test::Fixture`; the parent router contract applies.

#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp root");

	let Editor = crate::Support::Editor::Fn(Root.path());

	let Out = Root.path().join("Out");

	let Value = Policy::Policy::Fn(&Editor, &Out).expect("policy");

	for (Surface_Name, Command_ID) in [
		("VSCodeAPI/workspace/pickFolder", "_workbench.pickFixtureFolder"),

		(
			"VSCodeAPI/workspace/pickChainedFolder",

			"_workbench.pickFixtureChainedFolder",
		),
	] {
		let Row = crate::Support::Surface::Fn(&Value, Surface_Name);

		assert_eq!(Row["Effect"].as_str(), Some("Interactive"));

		assert_eq!(Row["Strategy"].as_str(), Some("Mock"));

		assert_eq!(Row["Channel"].as_str(), Some("WorkbenchQuickInput"));

		let Witness:Vec<&str> = Row["Witness"]
			.as_array()
			.expect("witness")
			.iter()
			.filter_map(Value::as_str)
			.collect();

		assert_eq!(
			Witness.len(),

			5,

			"surface -> helper -> command -> handler -> channel: {:?}",

			Witness
		);

		assert_eq!(Witness[0], Surface_Name);

		assert!(
			Witness[1].ends_with("#PickFolder")
				|| Witness[1].ends_with("#PickChainedFolder")
		);

		assert_eq!(Witness[2], format!("Command:{}", Command_ID));

		assert!(Witness[3].ends_with(&format!("#Command:{}", Command_ID)));

		assert_eq!(Witness[4], "Workbench/WorkbenchQuickInput/pick");

		let Evidence:Vec<&str> = Row["Evidence"]
			.as_array()
			.expect("evidence")
			.iter()
			.filter_map(Value::as_str)
			.collect();

		assert!(
			Evidence.iter().any(|Line| {
				Line.contains(&format!(
					"Command:{} -> {}#Command:{} -> \
					 Workbench/WorkbenchQuickInput/pick",
					Command_ID,

					"src/vs/workbench/browser/actions/workspaceCommands.ts",

					Command_ID
				))
			}),

			"evidence must record command -> handler -> channel: {:?}",

			Evidence
		);
	}

	let Missing =
		crate::Support::Surface::Fn(&Value, "VSCodeAPI/workspace/pickMissing");

	assert_eq!(Missing["Effect"].as_str(), Some("Pure"));

	let Unresolved:Vec<&str> = Missing["Unresolved"]
		.as_array()
		.expect("unresolved")
		.iter()
		.filter_map(Value::as_str)
		.collect();

	assert!(
		Unresolved.iter().any(|Fact| {
			Fact.contains("Command_Missing: _workbench.notRegistered")
		}),

		"unregistered command must stay unresolved: {:?}",

		Unresolved
	);
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use serde_json::Value;
