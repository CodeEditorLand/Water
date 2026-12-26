//! # Flow::Test::Corroboration::Generator::RouteState_Consumes_Generated_Corroboration: RouteState_Consumes_Generated_Corroboration
//!
//! ## Contract
//!
//! - Leaf `Generator::RouteState_Consumes_Generated_Corroboration` of
//!   `Flow::Test::Corroboration`; the parent router contract applies.

/// Proves `RouteState::Fn::Fn` consumes the generated ledger into
/// `Corroborated` rows and never promotes automatically.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fn();

	Corroboration::Fn::Fn(&Dir).expect("corroboration");

	let Value = RouteState::Fn::Fn(&Dir).expect("route state");

	assert_eq!(Value["counts"]["Corroborated"], json!(1));

	assert_eq!(Value["counts"]["Observed"], json!(1));

	assert_eq!(Value["counts"]["ProductTile"], json!(0));

	assert_eq!(Value["states"]["Corroborated"], json!(["VSCodeAPI/observed"]));

	assert_eq!(Value["states"]["Observed"], json!(["VSCodeAPI/noPolicy"]));

	RouteState::Check::Fn(&Dir).expect("ledger check");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, RouteState};
