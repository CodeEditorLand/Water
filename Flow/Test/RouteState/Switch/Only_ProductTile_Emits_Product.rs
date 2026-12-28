//! # Flow::Test::RouteState::Switch::Only_ProductTile_Emits_Product: Only_ProductTile_Emits_Product
//!
//! ## Contract
//!
//! - Leaf `Switch::Only_ProductTile_Emits_Product` of `Flow::Test::RouteState`;
//!   the parent router contract applies.

/// Proves only `ProductTile` emits product rows.
#[test]
fn Fn() {

	assert!(!RouteState::Switch::Emits_Product::Fn(State::DriverCandidate));

	assert!(!RouteState::Switch::Emits_Product::Fn(State::Observed));

	assert!(!RouteState::Switch::Emits_Product::Fn(State::Classified));

	assert!(!RouteState::Switch::Emits_Product::Fn(State::Corroborated));

	assert!(RouteState::Switch::Emits_Product::Fn(State::ProductTile));

	assert!(!RouteState::Switch::Emits_Product::Fn(State::Gap));
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
