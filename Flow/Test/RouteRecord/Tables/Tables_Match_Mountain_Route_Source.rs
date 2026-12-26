//! # Flow::Test::RouteRecord::Tables::Tables_Match_Mountain_Route_Source: Tables_Match_Mountain_Route_Source
//!
//! ## Contract
//!
//! - Leaf `Tables::Tables_Match_Mountain_Route_Source` of
//!   `Flow::Test::RouteRecord`; the parent router contract applies.

/// Proves the explicit profile/overlay tables stay aligned with Mountain's
/// `Route.rs` when the sibling Element tree is present.
#[test]
fn Fn() {

	let Source = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../../Mountain/Configuration/Source/Route.rs");

	if !Source.is_file() {
		return;
	}

	let Text =
		std::fs::read_to_string(&Source).expect("read Mountain Route.rs");

	for (Name, _) in Policy::RouteRecord::Constants::Profiles::Const {
		assert!(
			Text.contains(&format!("\"{Name}\"")),

			"profile {Name} missing from Mountain Route.rs"
		);
	}

	for (Name, _) in Policy::RouteRecord::Constants::Overlays::Const {
		assert!(
			Text.contains(&format!("\"{Name}\"")),

			"overlay {Name} missing from Mountain Route.rs"
		);
	}
}

use std::path::{Path, PathBuf};

use serde_json::Value;

use tempfile::TempDir;
