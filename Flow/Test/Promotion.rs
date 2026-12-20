//! # Flow::Test::Promotion: explicit ProductTile promotion contract
//!
//! ## Contract
//!
//! - Builds a temporary target fixture, generates `Corroboration.json` and
//!   `RouteState.json`, then runs `Promotion::Fn`.
//! - Proves corroborated rows are promoted to `ProductTile` with `Product:
//!   true`, `Gate: true`, `Corroborated: true` and `From: "Corroborated"`,
//!   `states`/`counts` are recomputed, `promotions` records the transition and
//!   the ledger passes `RouteState::Check`.
//! - Proves promotion is idempotent for already-promoted rows.
//! - Proves promotion refuses a missing `Corroboration.json`, a red
//!   `Coverage::Check` route gate, a `DriverCandidate` corroboration row and a
//!   non-independent corroboration row.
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
use ::Flow::{Corroboration, Promotion, RouteState};

/// Writes a fixture JSON file through the shared host owner.
fn Write(Dir:&Path, Name:&str, Value:&Value) {
	JSON::Write(&Dir.join(Name), Value).expect("fixture write");
}

/// Builds a green-route target fixture with one observed surface backed by a
/// Policy row and events.
fn Fixture() -> (TempDir, PathBuf) {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Dir = Temp.path().to_path_buf();

	Write(
		&Dir,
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

/// Generates corroboration and the route ledger for the fixture.
fn Prepared() -> (TempDir, PathBuf) {

	let (Temp, Dir) = Fixture();

	Corroboration::Fn(&Dir).expect("corroboration");

	let Value = RouteState::Fn(&Dir).expect("route state");

	assert_eq!(Value["counts"]["Corroborated"], json!(1));

	assert_eq!(Value["counts"]["ProductTile"], json!(0));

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

/// Proves corroborated rows promote to `ProductTile` with evidence, updated
/// states/counts and a recorded promotion.
#[test]
fn Promotes_Corroborated_Rows_To_ProductTile() {

	let (_Temp, Dir) = Prepared();

	let Summary = Promotion::Fn(&Dir).expect("promotion");

	assert_eq!(Summary["promoted"], json!(1));

	assert_eq!(Summary["productTile"], json!(1));

	assert_eq!(Summary["total"], json!(1));

	assert!(Summary["gate"].as_str().expect("gate").contains("gap 0"));

	let Value = JSON::Read(&Dir.join("RouteState.json")).expect("ledger");

	assert_eq!(Value["counts"]["ProductTile"], json!(1));

	assert_eq!(Value["counts"]["Corroborated"], json!(0));

	assert_eq!(Value["counts"]["Observed"], json!(0));

	assert_eq!(Value["counts"]["total"], json!(1));

	assert_eq!(Value["counts"]["corroborationRows"], json!(1));

	assert_eq!(Value["counts"]["corroborationCorroborated"], json!(0));

	assert_eq!(Value["states"]["ProductTile"], json!(["VSCodeAPI/observed"]));

	assert_eq!(Value["states"]["Corroborated"], json!([]));

	let Observed = Row(&Value, "VSCodeAPI/observed");

	assert_eq!(Observed["State"], json!("ProductTile"));

	assert_eq!(Observed["From"], json!("Corroborated"));

	assert_eq!(Observed["Corroborated"], json!(true));

	assert_eq!(Observed["Gate"], json!(true));

	assert_eq!(Observed["Product"], json!(true));

	assert_eq!(Observed["Classification"], json!("Observed"));

	assert_eq!(Observed["Witness"], json!("observed via probe"));

	assert_eq!(Observed["Corroboration"]["Independent"], json!(true));

	assert_eq!(Observed["Corroboration"]["Agree"], json!(true));

	assert_eq!(Value["promotions"].as_array().expect("promotions").len(), 1);

	assert_eq!(Value["promotions"][0]["Surface"], json!("VSCodeAPI/observed"));

	assert_eq!(Value["promotions"][0]["From"], json!("Corroborated"));

	assert_eq!(Value["promotions"][0]["To"], json!("ProductTile"));

	RouteState::Check(&Dir).expect("ledger check");
}

/// Proves a second promotion run is idempotent and does not duplicate the
/// promotion record.
#[test]
fn Promotion_Is_Idempotent() {

	let (_Temp, Dir) = Prepared();

	Promotion::Fn(&Dir).expect("first promotion");

	let Second = Promotion::Fn(&Dir).expect("second promotion");

	assert_eq!(Second["promoted"], json!(0));

	assert_eq!(Second["productTile"], json!(1));

	let Value = JSON::Read(&Dir.join("RouteState.json")).expect("ledger");

	assert_eq!(Value["counts"]["ProductTile"], json!(1));

	assert_eq!(Value["promotions"].as_array().expect("promotions").len(), 1);
}

/// Proves missing `Corroboration.json` is refused.
#[test]
fn Refuses_Missing_Corroboration() {

	let (_Temp, Dir) = Fixture();

	RouteState::Fn(&Dir).expect("route state");

	let Error = Promotion::Fn(&Dir).expect_err("missing corroboration");

	assert!(Error.contains("Corroboration_Missing"), "{Error}");
}

/// Proves a red route gate is refused before any promotion.
#[test]
fn Refuses_Red_Route_Gate() {

	let (_Temp, Dir) = Prepared();

	let Path = Dir.join("Coverage.json");

	let mut Coverage = JSON::Read(&Path).expect("coverage");

	Coverage["route"]["gap"] = json!(["VSCodeAPI/gap"]);

	JSON::Write(&Path, &Coverage).expect("write coverage");

	let Error = Promotion::Fn(&Dir).expect_err("red gate");

	assert!(Error.contains("Route_Gate"), "{Error}");

	assert!(Error.contains("gap 1"), "{Error}");

	let Value = JSON::Read(&Dir.join("RouteState.json")).expect("ledger");

	assert_eq!(Value["counts"]["ProductTile"], json!(0));
}

/// Proves a corroboration row for a `DriverCandidate` surface is refused
/// through `Promote`'s no-jump rule.
#[test]
fn Refuses_DriverCandidate_Promotion() {

	let (_Temp, Dir) = Fixture();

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

		"Corroboration.json",

		&json!([
			{
				"Agree": true,
				"Independent": true,
				"Sources": ["Harness/Events.json", "Policy.json"],
				"Surface": "VSCodeAPI/policyCandidate",
				"Witness": "source candidate",
			},
		]),
	);

	let Value = RouteState::Fn(&Dir).expect("route state");

	assert_eq!(
		Row(&Value, "VSCodeAPI/policyCandidate")["State"],

		json!("DriverCandidate")
	);

	let Error = Promotion::Fn(&Dir).expect_err("candidate jump");

	assert!(Error.contains("DriverCandidate_To_ProductTile"), "{Error}");
}

/// Proves non-independent corroboration evidence is refused.
#[test]
fn Refuses_Non_Independent_Corroboration() {

	let (_Temp, Dir) = Fixture();

	Write(
		&Dir,

		"Corroboration.json",

		&json!([
			{
				"Agree": true,
				"Independent": false,
				"Sources": ["Policy.json"],
				"Surface": "VSCodeAPI/observed",
				"Witness": "policy only",
			},
		]),
	);

	let Value = RouteState::Fn(&Dir).expect("route state");

	assert_eq!(Value["counts"]["Observed"], json!(1));

	let Error = Promotion::Fn(&Dir).expect_err("non-independent");

	assert!(Error.contains("Corroboration_Not_Independent"), "{Error}");
}
