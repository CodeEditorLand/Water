//! # Flow::Test::Promotion::Support::Prepared: Prepared

//! ## Contract
//!
//! - Leaf `Support::Prepared` of `Flow::Test::Promotion`; the parent router
//!   contract applies.

/// Generates corroboration and the route ledger for the fixture.
pub fn Fn() -> (TempDir, PathBuf) {

	let (Temp, Dir) = crate::Support::Fixture::Fn();

	Corroboration::Fn::Fn(&Dir).expect("corroboration");

	let Value = RouteState::Fn::Fn(&Dir).expect("route state");

	assert_eq!(Value["counts"]["Corroborated"], json!(1));

	assert_eq!(Value["counts"]["ProductTile"], json!(0));

	(Temp, Dir)
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, Promotion, RouteState};
