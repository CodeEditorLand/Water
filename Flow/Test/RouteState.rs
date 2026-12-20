//! # Flow::Test::RouteState: R2P2 route-state ledger and switch contract
//!
//! ## Contract
//!
//! - Builds a temporary target directory with `Coverage.json` route,
//!   `Policy.json` surfaces and `Unobservable.json` witnesses.
//! - Proves the initial state mapping: observed -> `Observed`, policySkipped /
//!   unobservable / control -> `Classified`, gap -> `Gap`, Policy-only rows ->
//!   `DriverCandidate`, with zero `Corroborated` / `ProductTile`.
//! - Proves `Promote` allows the valid chain, refuses `DriverCandidate ->
//!   ProductTile`, and refuses `ProductTile` without corroboration or gate;
//!   `Demote` returns rows to `Gap`.
//! - Proves `RouteState.json` is byte-deterministic across runs and
//!   directories, and `Check` accepts the ledger while refusing illegal product
//!   rows.
//! - Proves optional `Unobservable.json` / `Policy.json` absence, `Target/`
//!   resolution and missing `Coverage.json` refusal.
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
use ::Flow::{RouteState, RouteState::State};

/// Writes a fixture JSON file through the shared host owner.
fn Write(Dir:&Path, Name:&str, Value:&Value) {
	JSON::Write(&Dir.join(Name), Value).expect("fixture write");
}

/// A small target fixture with one observed row, one policy-skipped row, one
/// unobservable row, one control row, one gap row and one Policy-only
/// candidate.
fn Fixture() -> (TempDir, PathBuf) {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Dir = Temp.path().to_path_buf();

	Write(
		&Dir,
		"Coverage.json",
		&json!({
			"route": {
				"control": ["CDP/switch"],
				"counts": {
					"control": 1,
					"declared": 4,
					"gap": 1,
					"observed": 1,
					"policyMissing": 0,
					"policySkipped": 1,
					"unmatched": 0,
					"unobservable": 1,
				},
				"declared": [
					"VSCodeAPI/observed",
					"VSCodeAPI/policySkipped",
					"ExtHostRPC/unobservable",
					"VSCodeAPI/gap",
				],
				"gap": ["VSCodeAPI/gap"],
				"observed": ["VSCodeAPI/observed"],
				"policyMissing": [],
				"policySkipped": ["VSCodeAPI/policySkipped"],
				"unmatched": [],
				"unobservable": ["ExtHostRPC/unobservable"],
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
					"Reason": "observed via probe",
					"Skip": false,
					"Strategy": "Fuzz",
					"Surface": "VSCodeAPI/observed",
				},
				{
					"Effect": "External",
					"Reason": "reaches openExternal",
					"Skip": true,
					"Strategy": "Skip",
					"Surface": "VSCodeAPI/policySkipped",
				},
				{
					"Effect": "Read",
					"Reason": "source candidate",
					"Skip": false,
					"Strategy": "Fuzz",
					"Surface": "VSCodeAPI/policyCandidate",
				},
			],
		}),
	);

	Write(
		&Dir,
		"Unobservable.json",
		&json!([
			{
				"Surface": "ExtHostRPC/unobservable",
				"Witness": "no harness path addresses it",
			},
		]),
	);

	(Temp, Dir)
}

/// Finds one ledger row by surface.
fn Row<'A>(Value:&'A Value, Surface:&str) -> &'A Value {
	Value["surfaces"]
		.as_array()
		.expect("surfaces")
		.iter()
		.find(|Item| Item["Surface"].as_str() == Some(Surface))
		.unwrap_or_else(|| panic!("missing surface {Surface}"))
}

/// Proves the initial state mapping and counts from the fixture partition.
#[test]
fn RouteState_Maps_Partition_To_States() {
	let (_Temp, Dir) = Fixture();

	let Value = RouteState::Fn(&Dir).expect("route state");

	assert_eq!(Value["counts"]["total"], json!(6));

	assert_eq!(Value["counts"]["DriverCandidate"], json!(1));

	assert_eq!(Value["counts"]["Observed"], json!(1));

	assert_eq!(Value["counts"]["Classified"], json!(3));

	assert_eq!(Value["counts"]["Corroborated"], json!(0));

	assert_eq!(Value["counts"]["ProductTile"], json!(0));

	assert_eq!(Value["counts"]["Gap"], json!(1));

	assert_eq!(
		Value["states"]["DriverCandidate"],
		json!(["VSCodeAPI/policyCandidate"])
	);

	assert_eq!(Value["states"]["Observed"], json!(["VSCodeAPI/observed"]));

	assert_eq!(
		Value["states"]["Classified"],
		json!([
			"CDP/switch",
			"ExtHostRPC/unobservable",
			"VSCodeAPI/policySkipped",
		])
	);

	assert_eq!(Value["states"]["Gap"], json!(["VSCodeAPI/gap"]));

	assert_eq!(Value["states"]["Corroborated"], json!([]));

	assert_eq!(Value["states"]["ProductTile"], json!([]));

	let Observed = Row(&Value, "VSCodeAPI/observed");

	assert_eq!(Observed["State"], json!("Observed"));

	assert_eq!(Observed["From"], json!("DriverCandidate"));

	assert_eq!(Observed["Classification"], json!("Observed"));

	assert_eq!(Observed["Corroborated"], json!(false));

	assert_eq!(Observed["Gate"], json!(false));

	assert_eq!(Observed["Product"], json!(false));

	assert_eq!(Observed["Policy"]["Strategy"], json!("Fuzz"));

	let Policy_Skipped = Row(&Value, "VSCodeAPI/policySkipped");

	assert_eq!(Policy_Skipped["State"], json!("Classified"));

	assert_eq!(Policy_Skipped["Classification"], json!("PolicySkipped"));

	assert_eq!(Policy_Skipped["Witness"], json!("reaches openExternal"));

	let Unobservable = Row(&Value, "ExtHostRPC/unobservable");

	assert_eq!(Unobservable["State"], json!("Classified"));

	assert_eq!(Unobservable["Classification"], json!("Unobservable"));

	assert_eq!(Unobservable["Witness"], json!("no harness path addresses it"));

	let Control = Row(&Value, "CDP/switch");

	assert_eq!(Control["State"], json!("Classified"));

	assert_eq!(Control["Classification"], json!("Control"));

	assert_eq!(Control["Witness"], json!("control allowlist"));

	let Gap = Row(&Value, "VSCodeAPI/gap");

	assert_eq!(Gap["State"], json!("Gap"));

	assert_eq!(Gap["Classification"], json!("Gap"));

	let Candidate = Row(&Value, "VSCodeAPI/policyCandidate");

	assert_eq!(Candidate["State"], json!("DriverCandidate"));

	assert_eq!(Candidate["From"], json!(null));

	assert_eq!(Candidate["Classification"], json!("PolicyCandidate"));

	assert_eq!(Candidate["Product"], json!(false));

	assert_eq!(Value["inputs"]["Policy"]["present"], json!(true));

	assert_eq!(Value["inputs"]["Policy"]["rows"], json!(3));

	assert_eq!(Value["inputs"]["Unobservable"]["present"], json!(true));

	assert_eq!(Value["inputs"]["Unobservable"]["rows"], json!(1));

	assert_eq!(Value["promotions"], json!([]));

	assert_eq!(Value["demotions"], json!([]));

	let Detail = RouteState::Check(&Dir).expect("ledger check");

	assert!(Detail.contains("ProductTile 0"), "{Detail}");

	assert!(Detail.contains("Gap 1"), "{Detail}");
}

/// Proves valid chain promotions are accepted.
#[test]
fn Promote_Allows_Valid_Chain() {
	assert_eq!(
		RouteState::Promote(
			State::DriverCandidate,
			State::Observed,
			false,
			false
		),
		Ok(State::Observed)
	);

	assert_eq!(
		RouteState::Promote(
			State::DriverCandidate,
			State::Classified,
			false,
			false
		),
		Ok(State::Classified)
	);

	assert_eq!(
		RouteState::Promote(State::Observed, State::Classified, false, false),
		Ok(State::Classified)
	);

	assert_eq!(
		RouteState::Promote(State::Observed, State::Corroborated, true, false),
		Ok(State::Corroborated)
	);

	assert_eq!(
		RouteState::Promote(State::Observed, State::ProductTile, true, true),
		Ok(State::ProductTile)
	);

	assert_eq!(
		RouteState::Promote(
			State::Corroborated,
			State::ProductTile,
			true,
			true
		),
		Ok(State::ProductTile)
	);
}

/// Proves `DriverCandidate -> ProductTile` is refused even with evidence.
#[test]
fn Promote_Refuses_DriverCandidate_To_ProductTile() {
	let Error = RouteState::Promote(
		State::DriverCandidate,
		State::ProductTile,
		true,
		true,
	)
	.expect_err("must refuse jump");

	assert!(Error.contains("DriverCandidate_To_ProductTile"), "{Error}");
}

/// Proves `ProductTile` requires both corroboration and gate.
#[test]
fn Promote_Refuses_ProductTile_Without_Corroboration_Or_Gate() {
	let Missing_Both =
		RouteState::Promote(State::Observed, State::ProductTile, false, false)
			.expect_err("must refuse missing both");

	assert!(
		Missing_Both.contains("ProductTile_Requires_Corroboration_And_Gate"),
		"{Missing_Both}"
	);

	let Missing_Corroboration =
		RouteState::Promote(State::Observed, State::ProductTile, false, true)
			.expect_err("must refuse missing corroboration");

	assert!(
		Missing_Corroboration.contains("ProductTile_Requires_Corroboration"),
		"{Missing_Corroboration}"
	);

	let Missing_Gate =
		RouteState::Promote(State::Observed, State::ProductTile, true, false)
			.expect_err("must refuse missing gate");

	assert!(
		Missing_Gate.contains("ProductTile_Requires_Gate"),
		"{Missing_Gate}"
	);

	let Classified =
		RouteState::Promote(State::Classified, State::ProductTile, true, true)
			.expect_err("classified rows are not product");

	assert!(Classified.contains("ProductTile_From_Classified"), "{Classified}");

	let Corroborated_Jump = RouteState::Promote(
		State::DriverCandidate,
		State::Corroborated,
		true,
		true,
	)
	.expect_err("must refuse unobserved corroboration");

	assert!(
		Corroborated_Jump.contains("Corroborated_From_DriverCandidate"),
		"{Corroborated_Jump}"
	);
}

/// Proves `Demote` returns rows to `Gap` and refuses `Gap`.
#[test]
fn Demote_Returns_Rows_To_Gap_And_Refuses_Gap() {
	assert_eq!(RouteState::Demote(State::ProductTile), Ok(State::Gap));

	assert_eq!(RouteState::Demote(State::Observed), Ok(State::Gap));

	assert_eq!(RouteState::Demote(State::Classified), Ok(State::Gap));

	let Error = RouteState::Demote(State::Gap).expect_err("gap cannot demote");

	assert!(Error.contains("Already_Gap"), "{Error}");
}

/// Proves only `ProductTile` emits product rows.
#[test]
fn Only_ProductTile_Emits_Product() {
	assert!(!RouteState::Emits_Product(State::DriverCandidate));

	assert!(!RouteState::Emits_Product(State::Observed));

	assert!(!RouteState::Emits_Product(State::Classified));

	assert!(!RouteState::Emits_Product(State::Corroborated));

	assert!(RouteState::Emits_Product(State::ProductTile));

	assert!(!RouteState::Emits_Product(State::Gap));
}

/// Proves the ledger bytes are deterministic across repeated runs and distinct
/// directories.
#[test]
fn RouteState_Is_Deterministic() {
	let (_Temp_A, Dir_A) = Fixture();

	let (_Temp_B, Dir_B) = Fixture();

	let First = RouteState::Fn(&Dir_A).expect("first run");

	let Second = RouteState::Fn(&Dir_A).expect("second run");

	assert_eq!(First, Second);

	let Bytes_A = std::fs::read(Dir_A.join("RouteState.json")).expect("bytes");

	let Bytes_B = std::fs::read(Dir_B.join("RouteState.json")).expect("bytes");

	assert_eq!(Bytes_A, Bytes_B);
}

/// Proves `Check` accepts the generated ledger and refuses a `ProductTile` row
/// without corroboration and gate.
#[test]
fn Check_Refuses_ProductTile_Without_Evidence() {
	let (_Temp, Dir) = Fixture();

	RouteState::Fn(&Dir).expect("ledger");

	RouteState::Check(&Dir).expect("check");

	let Path = Dir.join("RouteState.json");

	let mut Value = JSON::Read(&Path).expect("read ledger");

	{
		let Rows = Value
			.get_mut("surfaces")
			.and_then(|Item| Item.as_array_mut())
			.expect("surfaces");

		let Observed = Rows
			.iter_mut()
			.find(|Item| Item["Surface"].as_str() == Some("VSCodeAPI/observed"))
			.expect("observed row");

		Observed["State"] = json!("ProductTile");

		Observed["From"] = json!("Corroborated");

		Observed["Corroborated"] = json!(false);

		Observed["Gate"] = json!(false);

		Observed["Product"] = json!(true);
	}

	JSON::Write(&Path, &Value).expect("write ledger");

	let Error = RouteState::Check(&Dir).expect_err("must refuse product");

	assert!(
		Error.contains("ProductTile_Requires_Corroboration_And_Gate"),
		"{Error}"
	);
}

/// Proves `Check` refuses a `DriverCandidate -> ProductTile` jump recorded in
/// the ledger.
#[test]
fn Check_Refuses_DriverCandidate_To_ProductTile_Jump() {
	let (_Temp, Dir) = Fixture();

	RouteState::Fn(&Dir).expect("ledger");

	let Path = Dir.join("RouteState.json");

	let mut Value = JSON::Read(&Path).expect("read ledger");

	{
		let Rows = Value
			.get_mut("surfaces")
			.and_then(|Item| Item.as_array_mut())
			.expect("surfaces");

		let Candidate = Rows
			.iter_mut()
			.find(|Item| {
				Item["Surface"].as_str() == Some("VSCodeAPI/policyCandidate")
			})
			.expect("candidate row");

		Candidate["State"] = json!("ProductTile");

		Candidate["From"] = json!("DriverCandidate");

		Candidate["Corroborated"] = json!(true);

		Candidate["Gate"] = json!(true);

		Candidate["Product"] = json!(true);
	}

	JSON::Write(&Path, &Value).expect("write ledger");

	let Error = RouteState::Check(&Dir).expect_err("must refuse jump");

	assert!(Error.contains("DriverCandidate_To_ProductTile"), "{Error}");
}

/// Proves `Unobservable.json` and `Policy.json` are optional.
#[test]
fn Optional_Inputs_Are_Accepted() {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Dir = Temp.path();

	Write(
		Dir,
		"Coverage.json",
		&json!({
			"route": {
				"control": [],
				"declared": ["VSCodeAPI/observed"],
				"gap": [],
				"observed": ["VSCodeAPI/observed"],
				"policyMissing": [],
				"policySkipped": [],
				"unmatched": [],
				"unobservable": [],
			},
			"unmatched": [],
		}),
	);

	let Value = RouteState::Fn(Dir).expect("ledger");

	assert_eq!(Value["inputs"]["Policy"]["present"], json!(false));

	assert_eq!(Value["inputs"]["Unobservable"]["present"], json!(false));

	assert_eq!(Value["counts"]["Observed"], json!(1));

	assert_eq!(Value["counts"]["DriverCandidate"], json!(0));

	RouteState::Check(Dir).expect("check");
}

/// Proves a Water root resolves to its `Target/` directory.
#[test]
fn Resolves_Target_Subdirectory() {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Root = Temp.path();

	let Target = Root.join("Target");

	std::fs::create_dir_all(&Target).expect("target dir");

	Write(
		&Target,
		"Coverage.json",
		&json!({
			"route": {
				"control": [],
				"declared": ["VSCodeAPI/observed"],
				"gap": [],
				"observed": ["VSCodeAPI/observed"],
				"policyMissing": [],
				"policySkipped": [],
				"unmatched": [],
				"unobservable": [],
			},
			"unmatched": [],
		}),
	);

	let Value = RouteState::Fn(Root).expect("ledger");

	assert_eq!(Value["counts"]["Observed"], json!(1));

	assert!(Target.join("RouteState.json").is_file());

	assert!(!Root.join("RouteState.json").is_file());
}

/// Proves missing `Coverage.json` is refused.
#[test]
fn Missing_Coverage_Is_Refused() {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Error = RouteState::Fn(Temp.path()).expect_err("must refuse");

	assert!(Error.contains("Coverage_Unreadable"), "{Error}");
}

/// Proves malformed `Unobservable.json` rows are refused.
#[test]
fn Malformed_Unobservable_Is_Refused() {
	let (_Temp, Dir) = Fixture();

	Write(
		&Dir,
		"Unobservable.json",
		&json!([
			{
				"Surface": "ExtHostRPC/unobservable",
			},
		]),
	);

	let Error = RouteState::Fn(&Dir).expect_err("must refuse");

	assert!(Error.contains("missing non-empty string `Witness`"), "{Error}");
}
