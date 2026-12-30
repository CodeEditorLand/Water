//! # Flow::Test::RouteState::State::RouteState_Maps_Partition_To_States: RouteState_Maps_Partition_To_States
//!
//! ## Contract
//!
//! - Leaf `State::RouteState_Maps_Partition_To_States` of
//!   `Flow::Test::RouteState`; the parent router contract applies.

/// Proves the initial state mapping and counts from the fixture partition.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fixture::Fn();

	let Value = RouteState::Fn::Fn(&Dir).expect("route state");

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

	let Observed = crate::Support::Text::Row::Fn(&Value, "VSCodeAPI/observed");

	assert_eq!(Observed["State"], json!("Observed"));

	assert_eq!(Observed["From"], json!("DriverCandidate"));

	assert_eq!(Observed["Classification"], json!("Observed"));

	assert_eq!(Observed["Corroborated"], json!(false));

	assert_eq!(Observed["Gate"], json!(false));

	assert_eq!(Observed["Product"], json!(false));

	assert_eq!(Observed["Policy"]["Strategy"], json!("Fuzz"));

	let Policy_Skipped =
		crate::Support::Text::Row::Fn(&Value, "VSCodeAPI/policySkipped");

	assert_eq!(Policy_Skipped["State"], json!("Classified"));

	assert_eq!(Policy_Skipped["Classification"], json!("PolicySkipped"));

	assert_eq!(Policy_Skipped["Witness"], json!("reaches openExternal"));

	let Unobservable =
		crate::Support::Text::Row::Fn(&Value, "ExtHostRPC/unobservable");

	assert_eq!(Unobservable["State"], json!("Classified"));

	assert_eq!(Unobservable["Classification"], json!("Unobservable"));

	assert_eq!(Unobservable["Witness"], json!("no harness path addresses it"));

	let Control = crate::Support::Text::Row::Fn(&Value, "CDP/switch");

	assert_eq!(Control["State"], json!("Classified"));

	assert_eq!(Control["Classification"], json!("Control"));

	assert_eq!(Control["Witness"], json!("control allowlist"));

	let Gap = crate::Support::Text::Row::Fn(&Value, "VSCodeAPI/gap");

	assert_eq!(Gap["State"], json!("Gap"));

	assert_eq!(Gap["Classification"], json!("Gap"));

	let Candidate =
		crate::Support::Text::Row::Fn(&Value, "VSCodeAPI/policyCandidate");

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

	let Detail = RouteState::Check::Fn(&Dir).expect("ledger check");

	assert!(Detail.contains("ProductTile 0"), "{Detail}");

	assert!(Detail.contains("Gap 1"), "{Detail}");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
