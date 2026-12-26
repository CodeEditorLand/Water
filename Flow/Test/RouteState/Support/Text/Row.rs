//! # Flow::Test::RouteState::Support::Text::Row: Row

//! ## Contract
//!
//! - Leaf `Support::Text::Row` of `Flow::Test::RouteState`; the parent router
//!   contract applies.

/// Finds one ledger row by surface.
pub fn Fn<'A>(Value:&'A Value, Surface:&str) -> &'A Value {

	Value["surfaces"]
		.as_array()
		.expect("surfaces")
		.iter()
		.find(|Item| Item["Surface"].as_str() == Some(Surface))
		.unwrap_or_else(|| panic!("missing surface {Surface}"))
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
