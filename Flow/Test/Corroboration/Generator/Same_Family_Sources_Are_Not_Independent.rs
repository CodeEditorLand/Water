//! # Flow::Test::Corroboration::Generator::Same_Family_Sources_Are_Not_Independent: Same_Family_Sources_Are_Not_Independent
//!
//! ## Contract
//!
//! - Leaf `Generator::Same_Family_Sources_Are_Not_Independent` of
//!   `Flow::Test::Corroboration`; the parent router contract applies.

/// Proves same-family source pairs are never independent: Harness+Replay
/// (Probe lineage) and Policy+Unobservable (Static lineage).
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fn();

	let Coverage_Path = Dir.join("Coverage.json");

	let mut Coverage = JSON::Read::Fn(&Coverage_Path).expect("coverage");

	Coverage["route"]["declared"] = json!([
		"ExtHostRPC/HarnessReplayShape",

		"ExtHostRPC/PolicyUnobservableShape",
	]);

	Coverage["route"]["observed"] = json!([
		"ExtHostRPC/HarnessReplayShape",

		"ExtHostRPC/PolicyUnobservableShape",
	]);

	JSON::Write::Fn(&Coverage_Path, &Coverage).expect("write coverage");

	let Policy_Path = Dir.join("Policy.json");

	let mut Policy = JSON::Read::Fn(&Policy_Path).expect("policy");

	Policy["surfaces"] = json!([
		{
			"Effect": "Read",
			"Reason": "policy witness",
			"Skip": false,
			"Strategy": "Fuzz",
			"Surface": "ExtHostRPC/PolicyUnobservableShape",
		},
	]);

	JSON::Write::Fn(&Policy_Path, &Policy).expect("write policy");

	crate::Support::Write::Fn(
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

	crate::Support::Write::Fn(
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

	crate::Support::Write::Fn(
		&Dir,

		"Unobservable.json",

		&json!([
			{
				"Surface": "ExtHostRPC/PolicyUnobservableShape",
				"Witness": "unobservable witness",
			},
		]),
	);

	let Value = Corroboration::Fn::Fn(&Dir).expect("corroboration");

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

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, RouteState};
