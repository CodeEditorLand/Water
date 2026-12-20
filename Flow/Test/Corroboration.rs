//! # Flow::Test::Corroboration: corroboration ledger generator contract
//!
//! ## Contract
//!
//! - Builds a temporary target directory with `Coverage.json` route,
//!   `Policy.json` surfaces and `Harness/Events.json`.
//! - Proves `Corroboration::Fn` emits one row per route-observed surface with
//!   a Policy witness: `Sources` `["Harness/Events.json","Policy.json"]`,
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

	Write(&Dir, "Harness/Events.json", &json!({"events": []}));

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

/// Proves missing `Policy.json` leaves every observed row uncorroborated.
#[test]
fn Missing_Policy_Yields_Empty_Ledger() {
	let (_Temp, Dir) = Fixture();

	std::fs::remove_file(Dir.join("Policy.json")).expect("remove policy");

	let Value = Corroboration::Fn(&Dir).expect("corroboration");

	assert_eq!(Value, json!([]));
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

	assert_eq!(
		Value["states"]["Corroborated"],
		json!(["VSCodeAPI/observed"])
	);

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
