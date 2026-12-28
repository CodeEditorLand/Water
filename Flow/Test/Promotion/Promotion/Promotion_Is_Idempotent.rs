//! # Flow::Test::Promotion::Promotion::Promotion_Is_Idempotent: Promotion_Is_Idempotent
//!
//! ## Contract
//!
//! - Leaf `Promotion::Promotion_Is_Idempotent` of `Flow::Test::Promotion`; the
//!   parent router contract applies.

/// Proves a second promotion run is idempotent and does not duplicate the
/// promotion record.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Prepared::Fn();

	Promotion::Fn(&Dir).expect("first promotion");

	let Second = Promotion::Fn(&Dir).expect("second promotion");

	assert_eq!(Second["promoted"], json!(0));

	assert_eq!(Second["productTile"], json!(1));

	let Value = JSON::Read::Fn(&Dir.join("RouteState.json")).expect("ledger");

	assert_eq!(Value["counts"]["ProductTile"], json!(1));

	assert_eq!(Value["promotions"].as_array().expect("promotions").len(), 1);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, Promotion, RouteState};
