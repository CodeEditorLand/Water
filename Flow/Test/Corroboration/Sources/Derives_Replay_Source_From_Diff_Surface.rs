//! # Flow::Test::Corroboration::Sources::Derives_Replay_Source_From_Diff_Surface: Derives_Replay_Source_From_Diff_Surface
//!
//! ## Contract
//!
//! - Leaf `Sources::Derives_Replay_Source_From_Diff_Surface` of
//!   `Flow::Test::Corroboration`; the parent router contract applies.

/// Proves replay diffs map surfaces and Replay collapses into Probe lineage.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fn();

	let Coverage_Path = Dir.join("Coverage.json");

	let mut Coverage = JSON::Read::Fn(&Coverage_Path).expect("coverage");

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

	JSON::Write::Fn(&Coverage_Path, &Coverage).expect("write coverage");

	let Policy_Path = Dir.join("Policy.json");

	let mut Policy = JSON::Read::Fn(&Policy_Path).expect("policy");

	Policy["surfaces"].as_array_mut().expect("surfaces").push(json!({
		"Effect": "Read",
		"Reason": "replay agrees",
		"Skip": false,
		"Strategy": "Fuzz",
		"Surface": "ExtHostRPC/MainThreadChatAgentsShape2",
	}));

	JSON::Write::Fn(&Policy_Path, &Policy).expect("write policy");

	crate::Support::Write::Fn(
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

	let Value = Corroboration::Fn::Fn(&Dir).expect("corroboration");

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

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, RouteState};
