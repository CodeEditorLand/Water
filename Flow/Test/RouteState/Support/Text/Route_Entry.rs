//! # Flow::Test::RouteState::Support::Text::Route_Entry: Route_Entry

//! ## Contract
//!
//! - Leaf `Support::Text::Route_Entry` of `Flow::Test::RouteState`; the parent
//!   router contract applies.

/// Finds one route row in a ledger by `ID`.
pub fn Fn<'A>(Value:&'A Value, ID:&str) -> &'A Value {

	Value["routes"]
		.as_array()
		.expect("routes")
		.iter()
		.find(|Item| Item["ID"].as_str() == Some(ID))
		.unwrap_or_else(|| panic!("missing route {ID}"))
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
