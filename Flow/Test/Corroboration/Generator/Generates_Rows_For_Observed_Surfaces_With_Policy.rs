//! # Flow::Test::Corroboration::Generator::Generates_Rows_For_Observed_Surfaces_With_Policy: Generates_Rows_For_Observed_Surfaces_With_Policy
//!
//! ## Contract
//!
//! - Leaf `Generator::Generates_Rows_For_Observed_Surfaces_With_Policy` of
//!   `Flow::Test::Corroboration`; the parent router contract applies.

/// Proves one row per observed surface with a Policy witness and none for a
/// missing Policy row.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fn();

	let Value = Corroboration::Fn::Fn(&Dir).expect("corroboration");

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
		JSON::Read::Fn(&Dir.join("Corroboration.json")).expect("read"),

		Value
	);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, RouteState};
