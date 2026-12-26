//! # Flow::Test::RouteState::Support::Text::Route_Count: Route_Count

//! ## Contract
//!
//! - Leaf `Support::Text::Route_Count` of `Flow::Test::RouteState`; the parent
//!   router contract applies.

/// Reads one generator-emitted route count from `Emit/Summary.json`.
pub fn Fn(Key:&str) -> u64 {

	let Summary:Value =
		serde_json::from_str(include_str!("../../../../../Emit/Summary.json"))
			.expect("Emit/Summary.json parses");

	Summary["route"]["counts"][Key].as_u64().unwrap_or_else(|| {
		panic!("missing route summary count {Key}: {Summary}")
	})
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
