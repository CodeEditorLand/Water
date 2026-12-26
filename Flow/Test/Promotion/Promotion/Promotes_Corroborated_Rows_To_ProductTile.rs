//! # Flow::Test::Promotion::Promotion::Promotes_Corroborated_Rows_To_ProductTile: Promotes_Corroborated_Rows_To_ProductTile
//!
//! ## Contract
//!
//! - Leaf `Promotion::Promotes_Corroborated_Rows_To_ProductTile` of
//!   `Flow::Test::Promotion`; the parent router contract applies.

/// Proves corroborated rows promote to `ProductTile` with evidence, updated
/// states/counts and a recorded promotion.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Prepared::Fn();

	let Summary = Promotion::Fn(&Dir).expect("promotion");

	assert_eq!(Summary["promoted"], json!(1));

	assert_eq!(Summary["productTile"], json!(1));

	assert_eq!(Summary["total"], json!(1));

	assert!(Summary["gate"].as_str().expect("gate").contains("gap 0"));

	let Value = JSON::Read::Fn(&Dir.join("RouteState.json")).expect("ledger");

	assert_eq!(Value["counts"]["ProductTile"], json!(1));

	assert_eq!(Value["counts"]["Corroborated"], json!(0));

	assert_eq!(Value["counts"]["Observed"], json!(0));

	assert_eq!(Value["counts"]["total"], json!(1));

	assert_eq!(Value["counts"]["corroborationRows"], json!(1));

	assert_eq!(Value["counts"]["corroborationCorroborated"], json!(0));

	assert_eq!(Value["states"]["ProductTile"], json!(["VSCodeAPI/observed"]));

	assert_eq!(Value["states"]["Corroborated"], json!([]));

	let Observed = crate::Support::Row::Fn(&Value, "VSCodeAPI/observed");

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

	RouteState::Check::Fn(&Dir).expect("ledger check");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, Promotion, RouteState};
