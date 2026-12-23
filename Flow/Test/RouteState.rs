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
//! - Proves rerunning `RouteState::Fn` after an explicit promotion preserves
//!   valid promoted `ProductTile` rows and promotion history without promoting
//!   unpromoted rows, and refuses `ProductTile_Corroboration_Lost` without
//!   rewriting the ledger when corroboration, independence, agreement or the
//!   route gap check no longer holds.
//! - Proves the build-organization route section: explicit `Policy.json`
//!   `routes` and the canonical `RouteRecord` fallback map valid named routes
//!   to `ProductTile`, valid combinations/profiles/overlays to
//!   `DriverCandidate`, and gated/invalid rows to `Classified`; `routeCounts`
//!   records `4` / `172` / `999` of the route total emitted in
//!   `Emit/Summary.json`, and the combination/profile/overlay counts are read
//!   from the same manifest; `Check` validates the route section; and
//!   rebuilding preserves promoted surface `ProductTile` rows (including the
//!   real `Target` ledger's `402` when present).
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
use ::Flow::{Promotion, RouteState, RouteState::State};

/// Writes a fixture JSON file through the shared host owner.
fn Write(Dir:&Path, Name:&str, Value:&Value) {
	JSON::Write::Fn(&Dir.join(Name), Value).expect("fixture write");
}

/// Reads one generator-emitted route count from `Emit/Summary.json`.
fn Route_Count(Key:&str) -> u64 {
	let Summary:Value =
		serde_json::from_str(include_str!("../../Emit/Summary.json"))
			.expect("Emit/Summary.json parses");

	Summary["route"]["counts"][Key].as_u64().unwrap_or_else(|| {
		panic!("missing route summary count {Key}: {Summary}")
	})
}

/// Reads the generator-emitted route total from `Emit/Summary.json`.
fn Route_Total() -> u64 { Route_Count("total") }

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

/// Generates corroboration, clears the fixture route gap and promotes the
/// observed surface through `Promotion::Fn`, returning the promoted target.
fn Promoted() -> (TempDir, PathBuf) {
	let (Temp, Dir) = Fixture();

	Write(
		&Dir,
		"Corroboration.json",
		&json!([
			{
				"Agree": true,
				"Independent": true,
				"Sources": ["replay:Replay.json", "oracle:Test/Configuration"],
				"Surface": "VSCodeAPI/observed",
				"Witness": "oracle test and replay agree with the probe event",
			},
		]),
	);

	let Coverage_Path = Dir.join("Coverage.json");

	let mut Coverage = JSON::Read::Fn(&Coverage_Path).expect("coverage");

	Coverage["route"]["gap"] = json!([]);

	Coverage["route"]["counts"]["gap"] = json!(0);

	JSON::Write::Fn(&Coverage_Path, &Coverage).expect("write coverage");

	assert_eq!(
		RouteState::Fn(&Dir).expect("route state")["counts"]["Corroborated"],
		json!(1)
	);

	let Summary = Promotion::Fn(&Dir).expect("promotion");

	assert_eq!(Summary["promoted"], json!(1));

	assert_eq!(Summary["productTile"], json!(1));

	(Temp, Dir)
}

/// Asserts a promoted ledger refuses a lost-corroboration rebuild without
/// rewriting `RouteState.json`.
fn Assert_Corroboration_Lost(Mutate:impl Fn(&Path)) {
	let (_Temp, Dir) = Promoted();

	let Ledger_Path = Dir.join("RouteState.json");

	let Before = std::fs::read(&Ledger_Path).expect("ledger bytes before");

	Mutate(&Dir);

	let Error =
		RouteState::Fn(&Dir).expect_err("must refuse lost corroboration");

	assert!(Error.contains("ProductTile_Corroboration_Lost"), "{Error}");

	assert!(Error.contains("VSCodeAPI/observed"), "{Error}");

	assert_eq!(
		Before,
		std::fs::read(&Ledger_Path).expect("ledger bytes after"),
		"refusal must not rewrite the ledger"
	);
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

	assert_eq!(Value["inputs"]["Corroboration"]["present"], json!(false));

	assert_eq!(Value["inputs"]["Corroboration"]["rows"], json!(0));

	assert_eq!(Value["counts"]["corroborationRows"], json!(0));

	assert_eq!(Value["counts"]["corroborationCorroborated"], json!(0));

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

	assert_eq!(First, RouteState::Fn(&Dir_A).expect("second run"));

	assert_eq!(First, RouteState::Fn(&Dir_B).expect("distinct directory run"));

	assert_eq!(
		std::fs::read(Dir_A.join("RouteState.json")).expect("bytes"),
		std::fs::read(Dir_B.join("RouteState.json")).expect("bytes")
	);
}

/// Proves `Check` accepts the generated ledger and refuses a `ProductTile` row
/// without corroboration and gate.
#[test]
fn Check_Refuses_ProductTile_Without_Evidence() {
	let (_Temp, Dir) = Fixture();

	RouteState::Fn(&Dir).expect("ledger");

	RouteState::Check(&Dir).expect("check");

	let Path = Dir.join("RouteState.json");

	let mut Value = JSON::Read::Fn(&Path).expect("read ledger");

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

	JSON::Write::Fn(&Path, &Value).expect("write ledger");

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

	let mut Value = JSON::Read::Fn(&Path).expect("read ledger");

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

	JSON::Write::Fn(&Path, &Value).expect("write ledger");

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

	assert_eq!(Value["inputs"]["Corroboration"]["present"], json!(false));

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

	assert_eq!(
		RouteState::Fn(Root).expect("ledger")["counts"]["Observed"],
		json!(1)
	);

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

/// Proves an observed row with an independent agreeing corroboration row
/// becomes `Corroborated`, never `ProductTile`.
#[test]
fn Corroboration_Marks_Observed_Rows_Corroborated() {
	let (_Temp, Dir) = Fixture();

	Write(
		&Dir,
		"Corroboration.json",
		&json!([
			{
				"Agree": true,
				"Independent": true,
				"Sources": ["replay:Replay.json", "oracle:Test/Configuration"],
				"Surface": "VSCodeAPI/observed",
				"Witness": "oracle test and replay agree with the probe event",
			},
		]),
	);

	let Value = RouteState::Fn(&Dir).expect("route state");

	assert_eq!(Value["counts"]["Corroborated"], json!(1));

	assert_eq!(Value["counts"]["Observed"], json!(0));

	assert_eq!(Value["counts"]["ProductTile"], json!(0));

	assert_eq!(Value["counts"]["Gap"], json!(1));

	assert_eq!(Value["counts"]["corroborationRows"], json!(1));

	assert_eq!(Value["counts"]["corroborationCorroborated"], json!(1));

	assert_eq!(Value["counts"]["corroborationDisagreements"], json!(0));

	assert_eq!(Value["counts"]["corroborationDisagreementGaps"], json!(0));

	assert_eq!(Value["counts"]["corroborationNotIndependent"], json!(0));

	assert_eq!(Value["states"]["Corroborated"], json!(["VSCodeAPI/observed"]));

	assert_eq!(Value["states"]["Observed"], json!([]));

	assert_eq!(Value["states"]["ProductTile"], json!([]));

	assert_eq!(Value["inputs"]["Corroboration"]["present"], json!(true));

	assert_eq!(Value["inputs"]["Corroboration"]["rows"], json!(1));

	assert_eq!(Value["corroboration"]["rows"], json!(1));

	assert_eq!(Value["corroboration"]["disagreements"], json!([]));

	let Observed = Row(&Value, "VSCodeAPI/observed");

	assert_eq!(Observed["State"], json!("Corroborated"));

	assert_eq!(Observed["From"], json!("Observed"));

	assert_eq!(Observed["Classification"], json!("Observed"));

	assert_eq!(Observed["Corroborated"], json!(true));

	assert_eq!(Observed["Gate"], json!(false));

	assert_eq!(Observed["Product"], json!(false));

	assert_eq!(
		Observed["Witness"],
		json!("oracle test and replay agree with the probe event")
	);

	assert_eq!(
		Observed["Corroboration"]["Sources"],
		json!(["oracle:Test/Configuration", "replay:Replay.json"])
	);

	assert_eq!(Observed["Corroboration"]["Independent"], json!(true));

	assert_eq!(Observed["Corroboration"]["Agree"], json!(true));

	assert_eq!(Value["promotions"], json!([]));

	let Detail = RouteState::Check(&Dir).expect("ledger check");

	assert!(Detail.contains("Corroborated 1"), "{Detail}");

	assert!(Detail.contains("ProductTile 0"), "{Detail}");
}

/// Proves an observed row whose corroboration disagrees stays `Gap` with a
/// `Disagreement` classification and witness.
#[test]
fn Corroboration_Disagreement_Stays_Gap() {
	let (_Temp, Dir) = Fixture();

	Write(
		&Dir,
		"Corroboration.json",
		&json!([
			{
				"Agree": false,
				"Independent": false,
				"Sources": ["oracle:Test/Configuration", "replay:Replay.json"],
				"Surface": "VSCodeAPI/observed",
				"Witness": "oracle result disagrees with the recorded replay",
			},
		]),
	);

	let Value = RouteState::Fn(&Dir).expect("route state");

	assert_eq!(Value["counts"]["Corroborated"], json!(0));

	assert_eq!(Value["counts"]["Observed"], json!(0));

	assert_eq!(Value["counts"]["ProductTile"], json!(0));

	assert_eq!(Value["counts"]["Gap"], json!(2));

	assert_eq!(Value["counts"]["corroborationRows"], json!(1));

	assert_eq!(Value["counts"]["corroborationCorroborated"], json!(0));

	assert_eq!(Value["counts"]["corroborationDisagreements"], json!(1));

	assert_eq!(Value["counts"]["corroborationDisagreementGaps"], json!(1));

	assert_eq!(Value["states"]["Corroborated"], json!([]));

	assert_eq!(
		Value["states"]["Gap"],
		json!(["VSCodeAPI/gap", "VSCodeAPI/observed"])
	);

	assert_eq!(
		Value["classifications"]["disagreement"],
		json!(["VSCodeAPI/observed"])
	);

	assert_eq!(
		Value["corroboration"]["disagreements"],
		json!(["VSCodeAPI/observed"])
	);

	let Observed = Row(&Value, "VSCodeAPI/observed");

	assert_eq!(Observed["State"], json!("Gap"));

	assert_eq!(Observed["From"], json!("Observed"));

	assert_eq!(Observed["Classification"], json!("Disagreement"));

	assert_eq!(Observed["Corroborated"], json!(false));

	assert_eq!(Observed["Product"], json!(false));

	assert_eq!(
		Observed["Witness"],
		json!("oracle result disagrees with the recorded replay")
	);

	assert_eq!(Observed["Corroboration"]["Agree"], json!(false));

	RouteState::Check(&Dir).expect("ledger check");
}

/// Proves corroboration needs an independent source and an observed row:
/// non-independent evidence leaves the row `Observed` and classified rows stay
/// `Classified`.
#[test]
fn Corroboration_Requires_Independent_Observed_Sources() {
	let (_Temp, Dir) = Fixture();

	Write(
		&Dir,
		"Corroboration.json",
		&json!([
			{
				"Agree": true,
				"Independent": false,
				"Sources": ["static:Policy.json"],
				"Surface": "VSCodeAPI/observed",
				"Witness": "policy row agrees but is not independent",
			},

			{
				"Agree": true,
				"Independent": true,
				"Sources": ["oracle:Test/Configuration", "static:Policy.json"],
				"Surface": "VSCodeAPI/policySkipped",
				"Witness": "oracle test passed but the surface is classified",
			},
		]),
	);

	let Value = RouteState::Fn(&Dir).expect("route state");

	assert_eq!(Value["counts"]["Corroborated"], json!(0));

	assert_eq!(Value["counts"]["Observed"], json!(1));

	assert_eq!(Value["counts"]["Classified"], json!(3));

	assert_eq!(Value["counts"]["corroborationRows"], json!(2));

	assert_eq!(Value["counts"]["corroborationCorroborated"], json!(0));

	assert_eq!(Value["counts"]["corroborationNotIndependent"], json!(1));

	assert_eq!(Value["counts"]["corroborationDisagreements"], json!(0));

	assert_eq!(Value["states"]["Corroborated"], json!([]));

	assert_eq!(
		Value["corroboration"]["notIndependent"],
		json!(["VSCodeAPI/observed"])
	);

	let Observed = Row(&Value, "VSCodeAPI/observed");

	assert_eq!(Observed["State"], json!("Observed"));

	assert_eq!(Observed["Corroborated"], json!(false));

	assert_eq!(Observed["Corroboration"]["Independent"], json!(false));

	assert_eq!(Observed["Witness"], json!(null));

	let Skipped = Row(&Value, "VSCodeAPI/policySkipped");

	assert_eq!(Skipped["State"], json!("Classified"));

	assert_eq!(Skipped["Corroborated"], json!(false));

	assert_eq!(Skipped["Witness"], json!("reaches openExternal"));

	RouteState::Check(&Dir).expect("ledger check");
}

/// Proves `RouteState::Fn` refuses `Independent:true` with `Agree:false` and
/// with same-family sources (Harness+Replay, Policy+Unobservable).
#[test]
fn Corroboration_Rejects_Invalid_Independence() {
	let Cases:Vec<(Value, &str)> = vec![
		(
			json!([
				{
					"Agree": false,
					"Independent": true,
					"Sources": ["oracle:Test/Configuration", "static:Policy.json"],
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

		let Error = RouteState::Fn(&Dir).expect_err("must refuse");

		assert!(Error.contains(Expected), "expected {Expected} in {Error}");
	}
}

/// Proves `Check` refuses a `Corroborated` row whose evidence loses family
/// independence or claims independence without agreement.
#[test]
fn Check_Rejects_Invalid_Independence() {
	let (_Temp, Dir) = Fixture();

	Write(
		&Dir,
		"Corroboration.json",
		&json!([
			{
				"Agree": true,
				"Independent": true,
				"Sources": ["oracle:Test/Configuration", "static:Policy.json"],
				"Surface": "VSCodeAPI/observed",
				"Witness": "oracle and policy agree",
			},
		]),
	);

	RouteState::Fn(&Dir).expect("ledger");

	RouteState::Check(&Dir).expect("check");

	let Path = Dir.join("RouteState.json");

	let mut Value = JSON::Read::Fn(&Path).expect("read ledger");

	{
		Value
			.get_mut("surfaces")
			.and_then(|Item| Item.as_array_mut())
			.expect("surfaces")
			.iter_mut()
			.find(|Item| Item["Surface"].as_str() == Some("VSCodeAPI/observed"))
			.expect("observed row")["Corroboration"]["Sources"] =
			json!(["Policy.json", "Unobservable.json"]);
	}

	JSON::Write::Fn(&Path, &Value).expect("write ledger");

	let Error = RouteState::Check(&Dir).expect_err("must refuse same family");

	assert!(Error.contains("Independent_Requires_Two_Families"), "{Error}");

	{
		let Rows = Value
			.get_mut("surfaces")
			.and_then(|Item| Item.as_array_mut())
			.expect("surfaces");

		let Observed = Rows
			.iter_mut()
			.find(|Item| Item["Surface"].as_str() == Some("VSCodeAPI/observed"))
			.expect("observed row");

		Observed["Corroboration"]["Sources"] =
			json!(["oracle:Test/Configuration", "static:Policy.json"]);

		Observed["Corroboration"]["Agree"] = json!(false);
	}

	JSON::Write::Fn(&Path, &Value).expect("write ledger");

	let Error = RouteState::Check(&Dir)
		.expect_err("must refuse independent without agreement");

	assert!(Error.contains("Independent_Requires_Agree"), "{Error}");
}

/// Proves malformed `Corroboration.json` files and rows are refused.
#[test]
fn Malformed_Corroboration_Is_Refused() {
	let Cases:Vec<(Value, &str)> = vec![
		(
			json!([
				{
					"Agree": true,
					"Independent": true,
					"Sources": [],
					"Surface": "VSCodeAPI/observed",
					"Witness": "empty sources",
				},
			]),
			"has empty `Sources`",
		),
		(
			json!([
				{
					"Agree": true,
					"Independent": true,
					"Sources": [""],
					"Surface": "VSCodeAPI/observed",
					"Witness": "empty source name",
				},
			]),
			"`Sources` must contain non-empty strings",
		),
		(
			json!([
				{
					"Agree": true,
					"Sources": ["oracle:Test/Configuration"],
					"Surface": "VSCodeAPI/observed",
					"Witness": "missing independent",
				},
			]),
			"missing boolean `Independent`",
		),
		(
			json!([
				{
					"Agree": "yes",
					"Independent": true,
					"Sources": ["oracle:Test/Configuration"],
					"Surface": "VSCodeAPI/observed",
					"Witness": "non-boolean agree",
				},
			]),
			"missing boolean `Agree`",
		),
		(
			json!([
				{
					"Agree": true,
					"Independent": true,
					"Sources": ["oracle:Test/Configuration"],
					"Surface": "VSCodeAPI/observed",
				},
			]),
			"missing non-empty string `Witness`",
		),
		(
			json!([
				{
					"Agree": true,
					"Independent": true,
					"Sources": ["oracle:Test/Configuration", "static:Policy.json"],
					"Surface": "VSCodeAPI/observed",
					"Witness": "first",
				},

				{
					"Agree": true,
					"Independent": true,
					"Sources": ["oracle:Test/Configuration", "static:Policy.json"],
					"Surface": "VSCodeAPI/observed",
					"Witness": "second",
				},
			]),
			"duplicate corroboration `Surface`",
		),
		(
			json!({
				"rows": [],
			}),
			"expected an array of corroboration rows",
		),
	];

	for (Rows, Expected) in Cases {
		let (_Temp, Dir) = Fixture();

		Write(&Dir, "Corroboration.json", &Rows);

		let Error = RouteState::Fn(&Dir).expect_err("must refuse");

		assert!(Error.contains(Expected), "expected {Expected} in {Error}");
	}
}

/// Proves `Check` refuses a `Corroborated` row without recorded evidence and a
/// `Disagreement` row outside `Gap`.
#[test]
fn Check_Refuses_Corroboration_Violations() {
	let (_Temp, Dir) = Fixture();

	Write(
		&Dir,
		"Corroboration.json",
		&json!([
			{
				"Agree": true,
				"Independent": true,
				"Sources": ["oracle:Test/Configuration", "static:Policy.json"],
				"Surface": "VSCodeAPI/observed",
				"Witness": "oracle test passed",
			},
		]),
	);

	RouteState::Fn(&Dir).expect("ledger");

	RouteState::Check(&Dir).expect("check");

	let Path = Dir.join("RouteState.json");

	let mut Missing_Evidence = JSON::Read::Fn(&Path).expect("read ledger");

	{
		Missing_Evidence
			.get_mut("surfaces")
			.and_then(|Item| Item.as_array_mut())
			.expect("surfaces")
			.iter_mut()
			.find(|Item| Item["Surface"].as_str() == Some("VSCodeAPI/observed"))
			.expect("observed row")["Corroboration"] = json!(null);
	}

	JSON::Write::Fn(&Path, &Missing_Evidence).expect("write ledger");

	let Error =
		RouteState::Check(&Dir).expect_err("must refuse missing evidence");

	assert!(Error.contains("Corroborated_Requires_Evidence"), "{Error}");

	let (_Temp_B, Dir_B) = Fixture();

	Write(
		&Dir_B,
		"Corroboration.json",
		&json!([
			{
				"Agree": false,
				"Independent": false,
				"Sources": ["oracle:Test/Configuration", "static:Policy.json"],
				"Surface": "VSCodeAPI/observed",
				"Witness": "oracle disagrees",
			},
		]),
	);

	RouteState::Fn(&Dir_B).expect("ledger");

	let Path_B = Dir_B.join("RouteState.json");

	let mut Disagreement = JSON::Read::Fn(&Path_B).expect("read ledger");

	{
		Disagreement
			.get_mut("surfaces")
			.and_then(|Item| Item.as_array_mut())
			.expect("surfaces")
			.iter_mut()
			.find(|Item| Item["Surface"].as_str() == Some("VSCodeAPI/observed"))
			.expect("observed row")["State"] = json!("Observed");
	}

	JSON::Write::Fn(&Path_B, &Disagreement).expect("write ledger");

	let Error = RouteState::Check(&Dir_B)
		.expect_err("must refuse disagreement outside gap");

	assert!(Error.contains("Disagreement_Requires_Gap"), "{Error}");
}

/// Proves corroboration ledgers are deterministic across directories even when
/// `Sources` are written unsorted.
#[test]
fn Corroboration_Is_Deterministic() {
	let (_Temp_A, Dir_A) = Fixture();

	let (_Temp_B, Dir_B) = Fixture();

	let Rows = json!([
		{
			"Agree": true,
			"Independent": true,
			"Sources": ["replay:Replay.json", "oracle:Test/Configuration"],
			"Surface": "VSCodeAPI/observed",
			"Witness": "oracle test and replay agree",
		},
	]);

	Write(&Dir_A, "Corroboration.json", &Rows);

	Write(&Dir_B, "Corroboration.json", &Rows);

	let First = RouteState::Fn(&Dir_A).expect("first");

	assert_eq!(First, RouteState::Fn(&Dir_A).expect("second"));

	assert_eq!(First, RouteState::Fn(&Dir_B).expect("other"));

	assert_eq!(
		std::fs::read(Dir_A.join("RouteState.json")).expect("bytes"),
		std::fs::read(Dir_B.join("RouteState.json")).expect("bytes")
	);

	assert_eq!(
		Row(&First, "VSCodeAPI/observed")["Corroboration"]["Sources"],
		json!(["oracle:Test/Configuration", "replay:Replay.json"])
	);
}

/// Proves rerunning `RouteState::Fn` after an explicit promotion preserves the
/// promoted `ProductTile` row, its evidence and the promotion history without
/// promoting unpromoted rows.
#[test]
fn RouteState_Preserves_Promoted_ProductTile_On_Rerun() {
	let (_Temp, Dir) = Promoted();

	let Promoted_Ledger =
		JSON::Read::Fn(&Dir.join("RouteState.json")).expect("promoted ledger");

	assert_eq!(Promoted_Ledger["counts"]["ProductTile"], json!(1));

	assert_eq!(
		Promoted_Ledger["promotions"].as_array().expect("promotions").len(),
		1
	);

	let Rerun = RouteState::Fn(&Dir).expect("rerun route state");

	assert_eq!(Rerun["counts"]["total"], json!(6));

	assert_eq!(Rerun["counts"]["ProductTile"], json!(1));

	assert_eq!(Rerun["counts"]["Corroborated"], json!(0));

	assert_eq!(Rerun["counts"]["DriverCandidate"], json!(2));

	assert_eq!(Rerun["counts"]["Classified"], json!(3));

	assert_eq!(Rerun["counts"]["Gap"], json!(0));

	assert_eq!(Rerun["states"]["ProductTile"], json!(["VSCodeAPI/observed"]));

	assert_eq!(Rerun["states"]["Corroborated"], json!([]));

	assert_eq!(Rerun["promotions"], Promoted_Ledger["promotions"]);

	let Observed = Row(&Rerun, "VSCodeAPI/observed");

	assert_eq!(Observed["State"], json!("ProductTile"));

	assert_eq!(Observed["From"], json!("Corroborated"));

	assert_eq!(Observed["Classification"], json!("Observed"));

	assert_eq!(Observed["Corroborated"], json!(true));

	assert_eq!(Observed["Gate"], json!(true));

	assert_eq!(Observed["Product"], json!(true));

	assert_eq!(
		Observed["Witness"],
		json!("oracle test and replay agree with the probe event")
	);

	assert_eq!(Observed["Corroboration"]["Independent"], json!(true));

	assert_eq!(Observed["Corroboration"]["Agree"], json!(true));

	assert_eq!(
		Row(&Rerun, "VSCodeAPI/policyCandidate")["State"],
		json!("DriverCandidate")
	);

	assert_eq!(
		Row(&Rerun, "VSCodeAPI/policySkipped")["State"],
		json!("Classified")
	);

	RouteState::Check(&Dir).expect("ledger check");

	assert_eq!(Rerun, RouteState::Fn(&Dir).expect("second rerun"));
}

/// Proves a previously promoted `ProductTile` whose corroboration is removed,
/// disagrees, loses independence or falls into the route gap is refused and the
/// existing ledger is left untouched.
#[test]
fn RouteState_Refuses_Promoted_ProductTile_When_Corroboration_Lost() {
	Assert_Corroboration_Lost(|Dir| {
		Write(Dir, "Corroboration.json", &json!([]));
	});

	Assert_Corroboration_Lost(|Dir| {
		Write(
			Dir,
			"Corroboration.json",
			&json!([
				{
					"Agree": false,
					"Independent": false,
					"Sources": ["oracle:Test/Configuration", "replay:Replay.json"],
					"Surface": "VSCodeAPI/observed",
					"Witness": "oracle disagrees with the recorded replay",
				},
			]),
		);
	});

	Assert_Corroboration_Lost(|Dir| {
		Write(
			Dir,
			"Corroboration.json",
			&json!([
				{
					"Agree": true,
					"Independent": false,
					"Sources": ["static:Policy.json"],
					"Surface": "VSCodeAPI/observed",
					"Witness": "policy row agrees but is not independent",
				},
			]),
		);
	});

	Assert_Corroboration_Lost(|Dir| {
		let Path = Dir.join("Coverage.json");

		let mut Coverage = JSON::Read::Fn(&Path).expect("coverage");

		Coverage["route"]["gap"] = json!(["VSCodeAPI/observed"]);

		JSON::Write::Fn(&Path, &Coverage).expect("write coverage");
	});
}

/// Finds one route row in a ledger by `ID`.
fn Route_Entry<'A>(Value:&'A Value, ID:&str) -> &'A Value {
	Value["routes"]
		.as_array()
		.expect("routes")
		.iter()
		.find(|Item| Item["ID"].as_str() == Some(ID))
		.unwrap_or_else(|| panic!("missing route {ID}"))
}

/// Proves explicit `Policy.json` `routes` rows map to the route section with
/// sorted IDs, `routeCounts`, `inputs.Policy.routes` and per-state rows.
#[test]
fn RouteState_Maps_Policy_Route_Section_To_States() {
	let (_Temp, Dir) = Fixture();

	let Policy_Path = Dir.join("Policy.json");

	let mut Policy = JSON::Read::Fn(&Policy_Path).expect("policy");

	let Wanted = [
		"R2",
		"R4",
		"R17",
		"Combination/Tauri/Static/CocoonNode/TauriIPC",
		"Combination/Electron/Static/CocoonNode/TauriIPC",
		"Profile/debug",
		"Overlay/Bundled",
	];

	let Rows:Vec<Value> = Policy::RouteRecord::Policy_Rows()
		.into_iter()
		.filter(|Row| Wanted.contains(&Row.ID.as_str()))
		.map(|Row| serde_json::to_value(Row).expect("policy row"))
		.collect();

	assert_eq!(Rows.len(), Wanted.len());

	Policy["routes"] = json!(Rows);

	JSON::Write::Fn(&Policy_Path, &Policy).expect("write policy");

	let Value = RouteState::Fn(&Dir).expect("route state");

	assert_eq!(Value["inputs"]["Policy"]["routes"], json!(7));

	assert_eq!(
		Value["routeCounts"],
		json!({
			"Classified": 3,
			"DriverCandidate": 3,
			"ProductTile": 1,
			"total": 7,
		})
	);

	assert_eq!(Value["counts"]["routeTotal"], json!(7));

	assert_eq!(Value["counts"]["routeProductTile"], json!(1));

	assert_eq!(Value["counts"]["routeDriverCandidate"], json!(3));

	assert_eq!(Value["counts"]["routeClassified"], json!(3));

	let Routes = Value["routes"].as_array().expect("routes");

	assert_eq!(Routes.len(), 7);

	let IDs:Vec<&str> =
		Routes.iter().filter_map(|Row| Row["ID"].as_str()).collect();

	assert!(
		IDs.windows(2).all(|Pair| Pair[0] < Pair[1]),
		"route rows must be sorted by unique ID: {IDs:?}"
	);

	let Valid_Route = Route_Entry(&Value, "R2");

	assert_eq!(Valid_Route["State"], json!("ProductTile"));

	assert_eq!(Valid_Route["Classification"], json!("ValidRoute"));

	assert_eq!(Valid_Route["Status"], json!("Valid"));

	assert_eq!(Valid_Route["Strategy"], json!("Fuzz"));

	let Gate_Route = Route_Entry(&Value, "R4");

	assert_eq!(Gate_Route["State"], json!("Classified"));

	assert_eq!(Gate_Route["Classification"], json!("Gate"));

	assert_eq!(Gate_Route["Strategy"], json!("Skip"));

	let Invalid_Route = Route_Entry(&Value, "R17");

	assert_eq!(Invalid_Route["State"], json!("Classified"));

	assert_eq!(Invalid_Route["Classification"], json!("Invalid"));

	assert!(
		Invalid_Route["Reason"]
			.as_str()
			.unwrap_or("")
			.starts_with("Invalid_Route: "),
		"{Invalid_Route}"
	);

	let Valid_Combination =
		Route_Entry(&Value, "Combination/Tauri/Static/CocoonNode/TauriIPC");

	assert_eq!(Valid_Combination["State"], json!("DriverCandidate"));

	assert_eq!(Valid_Combination["Classification"], json!("ValidVariant"));

	let Invalid_Combination =
		Route_Entry(&Value, "Combination/Electron/Static/CocoonNode/TauriIPC");

	assert_eq!(Invalid_Combination["State"], json!("Classified"));

	assert_eq!(Invalid_Combination["Classification"], json!("Invalid"));

	assert_eq!(
		Route_Entry(&Value, "Profile/debug")["State"],
		json!("DriverCandidate")
	);

	assert_eq!(
		Route_Entry(&Value, "Overlay/Bundled")["State"],
		json!("DriverCandidate")
	);

	RouteState::Check(&Dir).expect("ledger check");
}

/// Proves the canonical `RouteRecord` fallback populates the full emitted route
/// section with `4` `ProductTile`, `172` `DriverCandidate` and `999`
/// `Classified` rows and that `Check` accepts it.
#[test]
fn RouteState_Route_Section_Full_Coverage_Counts() {
	let (_Temp, Dir) = Fixture();

	let Value = RouteState::Fn(&Dir).expect("route state");

	assert_eq!(
		Value["routeCounts"],
		json!({
			"Classified": 999,
			"DriverCandidate": 172,
			"ProductTile": 4,
			"total": Route_Total(),
		})
	);

	assert_eq!(Value["counts"]["routeTotal"], json!(Route_Total()));

	assert_eq!(Value["counts"]["routeProductTile"], json!(4));

	assert_eq!(Value["counts"]["routeDriverCandidate"], json!(172));

	assert_eq!(Value["counts"]["routeClassified"], json!(999));

	assert_eq!(Value["inputs"]["Policy"]["routes"], json!(Route_Total()));

	let Routes = Value["routes"].as_array().expect("routes");

	assert_eq!(Routes.len(), Route_Total() as usize);

	let IDs:Vec<&str> =
		Routes.iter().filter_map(|Row| Row["ID"].as_str()).collect();

	assert!(
		IDs.windows(2).all(|Pair| Pair[0] < Pair[1]),
		"route rows must be sorted by unique ID"
	);

	assert_eq!(
		Routes
			.iter()
			.filter(|Row| Row["State"].as_str() == Some("ProductTile"))
			.count(),
		4
	);

	assert_eq!(
		Routes
			.iter()
			.filter(|Row| Row["State"].as_str() == Some("DriverCandidate"))
			.count(),
		172
	);

	assert_eq!(
		Routes
			.iter()
			.filter(|Row| Row["State"].as_str() == Some("Classified"))
			.count(),
		999
	);

	for ID in ["R1", "R2", "R3", "R42"] {
		assert_eq!(Route_Entry(&Value, ID)["State"], json!("ProductTile"));
	}

	assert_eq!(Route_Entry(&Value, "R4")["State"], json!("Classified"));

	assert_eq!(Route_Entry(&Value, "R17")["State"], json!("Classified"));

	assert_eq!(
		Routes
			.iter()
			.filter(|Row| {
				Row["Kind"].as_str() == Some("Combination")
					&& Row["Status"].as_str() == Some("Valid")
			})
			.count(),
		Route_Count("combinationsValid") as usize
	);

	assert_eq!(
		Routes
			.iter()
			.filter(|Row| {
				Row["Kind"].as_str() == Some("Combination")
					&& Row["Status"].as_str() == Some("Invalid")
			})
			.count(),
		Route_Count("combinationsInvalid") as usize
	);

	for Row in Routes.iter().filter(|Row| {
		Row["Kind"].as_str() == Some("Combination")
			&& Row["Status"].as_str() == Some("Invalid")
	}) {
		assert!(
			Row["Reason"].as_str().unwrap_or("").starts_with("Invalid_Route: "),
			"invalid combination must carry invariant reason: {Row}"
		);
	}

	assert_eq!(
		Routes
			.iter()
			.filter(|Row| Row["Kind"].as_str() == Some("Profile"))
			.count(),
		Route_Count("profiles") as usize
	);

	assert_eq!(
		Routes
			.iter()
			.filter(|Row| Row["Kind"].as_str() == Some("Overlay"))
			.count(),
		Route_Count("overlays") as usize
	);

	let Detail = RouteState::Check(&Dir).expect("ledger check");

	assert!(Detail.contains("ProductTile 0"), "{Detail}");
}

/// Proves rerunning `RouteState::Fn` keeps a promoted surface `ProductTile`
/// while the full route section is rebuilt, and the ledger stays valid.
#[test]
fn RouteState_Route_Section_Preserves_Surface_ProductTile() {
	let (_Temp, Dir) = Promoted();

	let Value = RouteState::Fn(&Dir).expect("route state");

	assert_eq!(Value["counts"]["ProductTile"], json!(1));

	assert_eq!(Value["states"]["ProductTile"], json!(["VSCodeAPI/observed"]));

	assert_eq!(
		Value["routeCounts"],
		json!({
			"Classified": 999,
			"DriverCandidate": 172,
			"ProductTile": 4,
			"total": Route_Total(),
		})
	);

	assert_eq!(
		Row(&Value, "VSCodeAPI/observed")["State"],
		json!("ProductTile")
	);

	assert_eq!(Row(&Value, "VSCodeAPI/observed")["Product"], json!(true));

	assert_eq!(
		Row(&Value, "VSCodeAPI/policyCandidate")["State"],
		json!("DriverCandidate")
	);

	RouteState::Check(&Dir).expect("ledger check");
}

/// Proves `Check` refuses malformed, unsorted, duplicate, invalid-state and
/// miscounted route sections.
#[test]
fn Check_Refuses_Invalid_Route_Section() {
	let Cases:Vec<(&str, Box<dyn Fn(&mut Value)>)> = vec![
		(
			"Route_Unknown_State",
			Box::new(|Value| {
				Value["routes"][0]["State"] = json!("Bogus");
			}),
		),
		(
			"Route_Unknown_Status",
			Box::new(|Value| {
				Value["routes"][0]["Status"] = json!("Maybe");
			}),
		),
		(
			"Routes_Unsorted",
			Box::new(|Value| {
				let Routes = Value["routes"].as_array_mut().expect("routes");

				Routes.swap(0, 1);
			}),
		),
		(
			"Duplicate_Route_ID",
			Box::new(|Value| {
				let Routes = Value["routes"].as_array_mut().expect("routes");

				let First = Routes[0].clone();

				Routes[1] = First;
			}),
		),
		(
			"Route_Classified_Missing_Reason",
			Box::new(|Value| {
				let Row = Value["routes"]
					.as_array_mut()
					.expect("routes")
					.iter_mut()
					.find(|Row| Row["State"].as_str() == Some("Classified"))
					.expect("classified row");

				Row["Reason"] = json!("");
			}),
		),
		(
			"Route_ProductTile_Invalid",
			Box::new(|Value| {
				let Row = Value["routes"]
					.as_array_mut()
					.expect("routes")
					.iter_mut()
					.find(|Row| Row["State"].as_str() == Some("ProductTile"))
					.expect("product row");

				Row["Status"] = json!("Gate");
			}),
		),
		(
			"Count_Mismatch: routeProductTile",
			Box::new(|Value| {
				Value["counts"]["routeProductTile"] = json!(5);
			}),
		),
	];

	for (Expected, Mutate) in Cases {
		let (_Temp, Dir) = Fixture();

		RouteState::Fn(&Dir).expect("ledger");

		let Path = Dir.join("RouteState.json");

		let mut Value = JSON::Read::Fn(&Path).expect("read ledger");

		Mutate(&mut Value);

		JSON::Write::Fn(&Path, &Value).expect("write ledger");

		let Error = RouteState::Check(&Dir).expect_err("must refuse");

		assert!(Error.contains(Expected), "expected {Expected} in {Error}");
	}
}

/// Proves the real `Target/RouteState.json` keeps `402` surface
/// `ProductTile` rows and the full route counts when present.
#[test]
fn Real_Target_Keeps_Surface_ProductTile_402_And_Route_Counts() {
	let Target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Target");

	let Ledger = Target.join("RouteState.json");

	if !Ledger.is_file() {
		return;
	}

	let Value = JSON::Read::Fn(&Ledger).expect("read real ledger");

	assert_eq!(Value["counts"]["ProductTile"], json!(402));

	assert_eq!(
		Value["routeCounts"],
		json!({
			"Classified": 999,
			"DriverCandidate": 172,
			"ProductTile": 4,
			"total": Route_Total(),
		})
	);

	assert_eq!(
		Value["routes"].as_array().expect("routes").len(),
		Route_Total() as usize
	);

	RouteState::Check(&Target).expect("real ledger check");
}
