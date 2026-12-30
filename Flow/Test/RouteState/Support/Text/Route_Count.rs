//! # Flow::Test::RouteState::Support::Text::Route_Count: Route_Count

//! ## Contract
//!
//! - Leaf `Support::Text::Route_Count` of `Flow::Test::RouteState`; the parent
//!   router contract applies.

/// Reads one canonical route count from the typed `Policy::RouteRecord::Rows`
/// owner.
pub fn Fn(Key:&str) -> u64 {

	let Rows = Policy::RouteRecord::Rows::Fn();

	match Key {
		"total" => Rows.len() as u64,

		"routes" => {
			Rows.iter().filter(|Row| Row.Kind == "Route").count() as u64
		},

		"combinations" => {
			Rows.iter().filter(|Row| Row.Kind == "Combination").count() as u64
		},

		"combinationsValid" => {
			Rows.iter()
				.filter(|Row| {
					Row.Kind == "Combination" && Row.Status == "Valid"
				})
				.count() as u64
		},

		"combinationsInvalid" => {
			Rows.iter()
				.filter(|Row| {
					Row.Kind == "Combination" && Row.Status == "Invalid"
				})
				.count() as u64
		},

		"profiles" => {
			Rows.iter().filter(|Row| Row.Kind == "Profile").count() as u64
		},

		"overlays" => {
			Rows.iter().filter(|Row| Row.Kind == "Overlay").count() as u64
		},

		"valid" => {
			Rows.iter().filter(|Row| Row.Status == "Valid").count() as u64
		},

		"invalid" => {
			Rows.iter().filter(|Row| Row.Status == "Invalid").count() as u64
		},

		"gate" => Rows.iter().filter(|Row| Row.Status == "Gate").count() as u64,

		_ => panic!("missing route summary count {Key}"),
	}
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
