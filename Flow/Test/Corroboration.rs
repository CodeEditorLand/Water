//! # Flow::Test::Corroboration: corroboration ledger generator contract
//!
//! ## Contract
//!
//! - Builds a temporary target directory with `Coverage.json` route,
//!   `Policy.json` surfaces and `Harness/Events.json`.
//! - Proves `Corroboration::Fn` emits one row per route-observed surface with a
//!   Policy witness: `Sources` `["Harness/Events.json","Policy.json"]`,
//!   `Independent`/`Agree` true and the Policy `Reason` (or first `Evidence`
//!   entry) as `Witness`.
//! - Proves route-observed surfaces without a Policy row are left
//!   uncorroborated, missing `Policy.json` yields an empty array, and the
//!   ledger is byte-deterministic across runs and directories.
//! - Proves `RouteState::Fn` consumes the generated ledger into `Corroborated`
//!   rows without automatic `ProductTile` promotion.
//! - Proves missing `Coverage.json` and missing events are refused.
//!
//! ## Limits
//!
//! - Fixture tests over temporary directories; they do not run against the real
//!   `Target/` tree.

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

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use Hosted::JSON;
use ::Flow::{Corroboration, RouteState};

/// Writes a fixture JSON file through the shared host owner.
fn Write(Dir:&Path, Name:&str, Value:&Value) {
	JSON::Write(&Dir.join(Name), Value).expect("fixture write");
}

/// Builds a target fixture with one policy-backed observed surface, one
/// observed surface without a Policy row, one Policy-only surface and an
/// events ledger.
fn Fixture() -> (TempDir, PathBuf) {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Dir = Temp.path().to_path_buf();

	Write(
		&Dir,
		"Coverage.json",
		&json!({
			"route": {
				"control": [],
				"declared": [
					"VSCodeAPI/noPolicy",
					"VSCodeAPI/observed",
				],
				"gap": [],
				"observed": [
					"VSCodeAPI/noPolicy",
					"VSCodeAPI/observed",
				],
				"policyMissing": [],
				"policySkipped": [],
				"unmatched": [],
				"unobservable": [],
			},
			"unmatched": [],
		}),
	);

	Write(
		&Dir,

		"Policy.json",

		&json!({
			"surfaces": [
				{
					"Effect": "Read",
					"Evidence": [
						"VSCodeAPI/observed => read [fuzz] (observed via probe)",
					],
					"Reason": "observed via probe",
					"Skip": false,
					"Strategy": "Fuzz",
					"Surface": "VSCodeAPI/observed",
				},
				{
					"Effect": "Read",
					"Reason": "source candidate",
					"Skip": false,
					"Strategy": "Fuzz",
					"Surface": "VSCodeAPI/policyOnly",
				},
			],
		}),
	);

	Write(
		&Dir,

		"Harness/Events.json",

		&json!({
			"events": [
				{
					"Port": "VSCodeAPI/observed",
				},
			],
		}),
	);

	(Temp, Dir)
}

/// Proves one row per observed surface with a Policy witness and none for a
/// missing Policy row.
#[test]
fn Generates_Rows_For_Observed_Surfaces_With_Policy() {

	let (_Temp, Dir) = Fixture();

	let Value = Corroboration::Fn(&Dir).expect("corroboration");

	let Rows = Value.as_array().expect("array");

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0]["Surface"], json!("VSCodeAPI/observed"));

	assert_eq!(
		Rows[0]["Sources"],

		json!(["Harness/Events.json", "Policy.json"])
	);

	assert_eq!(Rows[0]["Independent"], json!(true));

	assert_eq!(Rows[0]["Agree"], json!(true));

	assert_eq!(Rows[0]["Witness"], json!("observed via probe"));

	assert_eq!(
		JSON::Read(&Dir.join("Corroboration.json")).expect("read"),

		Value
	);
}

/// Proves `Evidence` is the witness fallback when `Reason` is empty.
#[test]
fn Falls_Back_To_Policy_Evidence() {

	let (_Temp, Dir) = Fixture();

	Write(
		&Dir,

		"Policy.json",

		&json!({
			"surfaces": [
				{
					"Effect": "Read",
					"Evidence": [
						"VSCodeAPI/observed => read [fuzz] (evidence witness)",
					],
					"Reason": "",
					"Skip": false,
					"Strategy": "Fuzz",
					"Surface": "VSCodeAPI/observed",
				},
			],
		}),
	);

	let Value = Corroboration::Fn(&Dir).expect("corroboration");

	let Rows = Value.as_array().expect("array");

	assert_eq!(Rows.len(), 1);

	assert_eq!(
		Rows[0]["Witness"],

		json!("VSCodeAPI/observed => read [fuzz] (evidence witness)")
	);
}

/// Proves missing `Policy.json` leaves only the probe source and is not
/// independent.
#[test]
fn Missing_Policy_Leaves_Single_Source_Not_Independent() {

	let (_Temp, Dir) = Fixture();

	std::fs::remove_file(Dir.join("Policy.json")).expect("remove policy");

	let Value = Corroboration::Fn(&Dir).expect("corroboration");

	let Rows = Value.as_array().expect("array");

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0]["Surface"], json!("VSCodeAPI/observed"));

	assert_eq!(Rows[0]["Sources"], json!(["Harness/Events.json"]));

	assert_eq!(Rows[0]["Independent"], json!(false));

	assert_eq!(Rows[0]["Agree"], json!(true));

	assert_eq!(Rows[0]["Witness"], json!("sources agree: Harness/Events.json"));
}

/// Proves the ledger bytes are deterministic across runs and directories.
#[test]
fn Corroboration_Is_Deterministic() {

	let (_Temp_A, Dir_A) = Fixture();

	let (_Temp_B, Dir_B) = Fixture();

	let First = Corroboration::Fn(&Dir_A).expect("first");

	let Second = Corroboration::Fn(&Dir_A).expect("second");

	assert_eq!(First, Second);

	let Other = Corroboration::Fn(&Dir_B).expect("other");

	assert_eq!(First, Other);

	let Bytes_A =
		std::fs::read(Dir_A.join("Corroboration.json")).expect("bytes");

	let Bytes_B =
		std::fs::read(Dir_B.join("Corroboration.json")).expect("bytes");

	assert_eq!(Bytes_A, Bytes_B);
}

/// Proves oracle derivation maps a normalized suite/test-file stem to a
/// normalized surface leaf (case-insensitive, `Shape` removed).
#[test]
fn Derives_Oracle_Source_From_Normalized_Test_Stem() {

	let (_Temp, Dir) = Fixture();

	let Coverage_Path = Dir.join("Coverage.json");

	let mut Coverage = JSON::Read(&Coverage_Path).expect("coverage");

	Coverage["route"]["declared"] = json!([
		"VSCodeAPI/noPolicy",

		"VSCodeAPI/observed",

		"ExtHostRPC/ExtHostCommentsShape",
	]);

	Coverage["route"]["observed"] = json!([
		"VSCodeAPI/noPolicy",

		"VSCodeAPI/observed",

		"ExtHostRPC/ExtHostCommentsShape",
	]);

	JSON::Write(&Coverage_Path, &Coverage).expect("write coverage");

	let Policy_Path = Dir.join("Policy.json");

	let mut Policy = JSON::Read(&Policy_Path).expect("policy");

	Policy["surfaces"].as_array_mut().expect("surfaces").push(json!({
		"Effect": "Read",
		"Reason": "oracle agrees",
		"Skip": false,
		"Strategy": "Fuzz",
		"Surface": "ExtHostRPC/ExtHostCommentsShape",
	}));

	JSON::Write(&Policy_Path, &Policy).expect("write policy");

	Write(
		&Dir,

		"OracleExecution.json",

		&json!({
			"cases": [
				{
					"file": "src/vs/workbench/api/test/common/extHostComments.test.ts",
					"status": "passed",
					"suite": "ExtHostComments",
					"test": "example",
				},
			],
		}),
	);

	let Value = Corroboration::Fn(&Dir).expect("corroboration");

	let Rows = Value.as_array().expect("array");

	let Row = Rows
		.iter()
		.find(|Item| {
			Item["Surface"] == json!("ExtHostRPC/ExtHostCommentsShape")
		})
		.expect("oracle row");

	assert_eq!(Row["Sources"], json!(["OracleExecution.json", "Policy.json"]));

	assert_eq!(Row["Independent"], json!(true));

	assert_eq!(Row["Agree"], json!(true));

	assert_eq!(Row["Witness"], json!("oracle agrees"));
}

/// Proves replay diffs map surfaces and Replay collapses into Probe lineage.
#[test]
fn Derives_Replay_Source_From_Diff_Surface() {

	let (_Temp, Dir) = Fixture();

	let Coverage_Path = Dir.join("Coverage.json");

	let mut Coverage = JSON::Read(&Coverage_Path).expect("coverage");

	Coverage["route"]["declared"] = json!([
		"VSCodeAPI/noPolicy",

		"VSCodeAPI/observed",

		"ExtHostRPC/MainThreadChatAgentsShape2",
	]);

	Coverage["route"]["observed"] = json!([
		"VSCodeAPI/noPolicy",

		"VSCodeAPI/observed",

		"ExtHostRPC/MainThreadChatAgentsShape2",
	]);

	JSON::Write(&Coverage_Path, &Coverage).expect("write coverage");

	let Policy_Path = Dir.join("Policy.json");

	let mut Policy = JSON::Read(&Policy_Path).expect("policy");

	Policy["surfaces"].as_array_mut().expect("surfaces").push(json!({
		"Effect": "Read",
		"Reason": "replay agrees",
		"Skip": false,
		"Strategy": "Fuzz",
		"Surface": "ExtHostRPC/MainThreadChatAgentsShape2",
	}));

	JSON::Write(&Policy_Path, &Policy).expect("write policy");

	Write(
		&Dir,

		"Replay.json",

		&json!({
			"diffs": [
				{
					"Surface": "ExtHostRPC/MainThreadChatAgentsShape2",
				},
			],
		}),
	);

	let Value = Corroboration::Fn(&Dir).expect("corroboration");

	let Rows = Value.as_array().expect("array");

	let Row = Rows
		.iter()
		.find(|Item| {
			Item["Surface"] == json!("ExtHostRPC/MainThreadChatAgentsShape2")
		})
		.expect("replay row");

	assert_eq!(Row["Sources"], json!(["Policy.json", "Replay.json"]));

	assert_eq!(Row["Independent"], json!(true));

	assert_eq!(Row["Agree"], json!(true));

	assert_eq!(Row["Witness"], json!("replay agrees"));
}

/// Proves same-family source pairs are never independent: Harness+Replay
/// (Probe lineage) and Policy+Unobservable (Static lineage).
#[test]
fn Same_Family_Sources_Are_Not_Independent() {

	let (_Temp, Dir) = Fixture();

	let Coverage_Path = Dir.join("Coverage.json");

	let mut Coverage = JSON::Read(&Coverage_Path).expect("coverage");

	Coverage["route"]["declared"] = json!([
		"ExtHostRPC/HarnessReplayShape",

		"ExtHostRPC/PolicyUnobservableShape",
	]);

	Coverage["route"]["observed"] = json!([
		"ExtHostRPC/HarnessReplayShape",

		"ExtHostRPC/PolicyUnobservableShape",
	]);

	JSON::Write(&Coverage_Path, &Coverage).expect("write coverage");

	let Policy_Path = Dir.join("Policy.json");

	let mut Policy = JSON::Read(&Policy_Path).expect("policy");

	Policy["surfaces"] = json!([
		{
			"Effect": "Read",
			"Reason": "policy witness",
			"Skip": false,
			"Strategy": "Fuzz",
			"Surface": "ExtHostRPC/PolicyUnobservableShape",
		},
	]);

	JSON::Write(&Policy_Path, &Policy).expect("write policy");

	Write(
		&Dir,

		"Harness/Events.json",

		&json!({
			"events": [
				{
					"Port": "ExtHostRPC/HarnessReplayShape",
				},
			],
		}),
	);

	Write(
		&Dir,

		"Replay.json",

		&json!({
			"diffs": [
				{
					"Surface": "ExtHostRPC/HarnessReplayShape",
				},
			],
		}),
	);

	Write(
		&Dir,

		"Unobservable.json",

		&json!([
			{
				"Surface": "ExtHostRPC/PolicyUnobservableShape",
				"Witness": "unobservable witness",
			},
		]),
	);

	let Value = Corroboration::Fn(&Dir).expect("corroboration");

	let Rows = Value.as_array().expect("array");

	let Harness_Replay = Rows
		.iter()
		.find(|Item| Item["Surface"] == json!("ExtHostRPC/HarnessReplayShape"))
		.expect("harness replay row");

	assert_eq!(
		Harness_Replay["Sources"],

		json!(["Harness/Events.json", "Replay.json"])
	);

	assert_eq!(Harness_Replay["Independent"], json!(false));

	assert_eq!(Harness_Replay["Agree"], json!(true));

	let Policy_Unobservable = Rows
		.iter()
		.find(|Item| {
			Item["Surface"] == json!("ExtHostRPC/PolicyUnobservableShape")
		})
		.expect("policy unobservable row");

	assert_eq!(
		Policy_Unobservable["Sources"],

		json!(["Policy.json", "Unobservable.json"])
	);

	assert_eq!(Policy_Unobservable["Independent"], json!(false));

	assert_eq!(Policy_Unobservable["Agree"], json!(true));
}

/// Proves `Rows_Of` refuses `Independent:true` with `Agree:false` and with
/// fewer than two distinct known source lineages.
#[test]
fn Rows_Of_Rejects_Invalid_Independence() {

	let Cases:Vec<(Value, &str)> = vec![
		(
			json!([
				{
					"Agree": false,
					"Independent": true,
					"Sources": ["oracle:Test/Configuration", "replay:Replay.json"],
					"Surface": "VSCodeAPI/observed",
					"Witness": "independent without agreement",
				},
			]),

			"Independent_Requires_Agree",
		),

		(
			json!([
				{
					"Agree": true,
					"Independent": true,
					"Sources": ["Harness/Events.json", "Replay.json"],
					"Surface": "VSCodeAPI/observed",
					"Witness": "same probe lineage",
				},
			]),

			"Independent_Requires_Two_Families",
		),

		(
			json!([
				{
					"Agree": true,
					"Independent": true,
					"Sources": ["Policy.json", "Unobservable.json"],
					"Surface": "VSCodeAPI/observed",
					"Witness": "same static lineage",
				},
			]),

			"Independent_Requires_Two_Families",
		),
	];

	for (Rows, Expected) in Cases {
		let (_Temp, Dir) = Fixture();

		Write(&Dir, "Corroboration.json", &Rows);

		let Error =
			Corroboration::Rows_Of(&Dir, &Dir).expect_err("must refuse");

		assert!(Error.contains(Expected), "expected {Expected} in {Error}");
	}
}

/// Proves `RouteState::Fn` consumes the generated ledger into `Corroborated`
/// rows and never promotes automatically.
#[test]
fn RouteState_Consumes_Generated_Corroboration() {

	let (_Temp, Dir) = Fixture();

	Corroboration::Fn(&Dir).expect("corroboration");

	let Value = RouteState::Fn(&Dir).expect("route state");

	assert_eq!(Value["counts"]["Corroborated"], json!(1));

	assert_eq!(Value["counts"]["Observed"], json!(1));

	assert_eq!(Value["counts"]["ProductTile"], json!(0));

	assert_eq!(Value["states"]["Corroborated"], json!(["VSCodeAPI/observed"]));

	assert_eq!(Value["states"]["Observed"], json!(["VSCodeAPI/noPolicy"]));

	RouteState::Check(&Dir).expect("ledger check");
}

/// Proves missing `Coverage.json` and missing events are refused.
#[test]
fn Missing_Inputs_Are_Refused() {

	let Temp = tempfile::tempdir().expect("tempdir");

	let Error = Corroboration::Fn(Temp.path()).expect_err("missing coverage");

	assert!(Error.contains("Coverage_Unreadable"), "{Error}");

	let (_Temp, Dir) = Fixture();

	std::fs::remove_file(Dir.join("Harness").join("Events.json"))
		.expect("remove events");

	let Error = Corroboration::Fn(&Dir).expect_err("missing events");

	assert!(Error.contains("Events_Missing"), "{Error}");
}
