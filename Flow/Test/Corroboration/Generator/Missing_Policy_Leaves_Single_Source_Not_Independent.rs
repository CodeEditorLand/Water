//! # Flow::Test::Corroboration::Generator::Missing_Policy_Leaves_Single_Source_Not_Independent: Missing_Policy_Leaves_Single_Source_Not_Independent
//!
//! ## Contract
//!
//! - Leaf `Generator::Missing_Policy_Leaves_Single_Source_Not_Independent` of
//!   `Flow::Test::Corroboration`; the parent router contract applies.

/// Proves missing `Policy.json` leaves only the probe source and is not
/// independent.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fn();

	std::fs::remove_file(Dir.join("Policy.json")).expect("remove policy");

	let Value = Corroboration::Fn::Fn(&Dir).expect("corroboration");

	let Rows = Value.as_array().expect("array");

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0]["Surface"], json!("VSCodeAPI/observed"));

	assert_eq!(Rows[0]["Sources"], json!(["Harness/Events.json"]));

	assert_eq!(Rows[0]["Independent"], json!(false));

	assert_eq!(Rows[0]["Agree"], json!(true));

	assert_eq!(Rows[0]["Witness"], json!("sources agree: Harness/Events.json"));
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, RouteState};
