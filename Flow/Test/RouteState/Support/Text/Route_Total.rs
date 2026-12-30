//! # Flow::Test::RouteState::Support::Text::Route_Total: Route_Total

//! ## Contract
//!
//! - Leaf `Support::Text::Route_Total` of `Flow::Test::RouteState`; the parent
//!   router contract applies.

/// Reads the canonical route total from the typed `Policy::RouteRecord::Rows`
/// owner.
pub fn Fn() -> u64 { crate::Support::Text::Route_Count::Fn("total") }

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Promotion, RouteState, RouteState::State::Enum as State};
