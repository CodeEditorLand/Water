//! # LibraryExtension::Test::Probe::UI::UI_Driver_Falls_Back_To_Fixed_Sequence_Without_Scenarios: UI_Driver_Falls_Back_To_Fixed_Sequence_Without_Scenarios
//!
//! ## Contract
//!
//! - Leaf `UI::UI_Driver_Falls_Back_To_Fixed_Sequence_Without_Scenarios` of
//!   `LibraryExtension::Test::Probe`; the parent router contract applies.

/// Proves the built extension falls back to the fixed UI sequence when no
/// `UIScenarios.json` is present.
#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("temp dir");

	let Out = crate::Support::Helper::Build_UI_Extension::Fn(Dir.path(), None);

	assert!(!Out.join("UIScenarios.json").exists(), "no scenario table copied");

	let Result = crate::Support::Helper::Run_UI_Runner::Fn(Dir.path(), &Out);

	assert!(
		Result
			.get("loaded")
			.and_then(Value::as_array)
			.expect("loaded array")
			.is_empty(),

		"no scenarios loaded"
	);

	let Steps:Vec<String> = Result
		.get("steps")
		.and_then(Value::as_array)
		.expect("steps array")
		.iter()
		.map(|Item| Item.as_str().expect("step").to_string())
		.collect();

	assert_eq!(Steps.len(), 22, "fixed fallback sequence length: {Steps:?}");

	assert_eq!(Steps.first().map(String::as_str), Some("open:ok"));

	assert_eq!(Steps.last().map(String::as_str), Some("close_all:ok"));

	assert!(
		Steps.iter().all(|Item| Item.ends_with(":ok")),

		"all fallback steps succeed: {Steps:?}"
	);
}

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use LibraryExtension::Build;
