//! # Flow::Test::Promotion::Refuse::Refuses_Missing_Corroboration: Refuses_Missing_Corroboration
//!
//! ## Contract
//!
//! - Leaf `Refuse::Refuses_Missing_Corroboration` of `Flow::Test::Promotion`;
//!   the parent router contract applies.

/// Proves missing `Corroboration.json` is refused.
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fn();

	RouteState::Fn::Fn(&Dir).expect("route state");

	let Error = Promotion::Fn(&Dir).expect_err("missing corroboration");

	assert!(Error.contains("Corroboration_Missing"), "{Error}");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, Promotion, RouteState};
