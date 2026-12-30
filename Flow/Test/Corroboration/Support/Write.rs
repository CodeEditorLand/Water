//! # Flow::Test::Corroboration::Support::Write: Write

//! ## Contract
//!
//! - Leaf `Support::Write` of `Flow::Test::Corroboration`; the parent router
//!   contract applies.

/// Writes a fixture JSON file through the shared host owner.
pub fn Fn(Dir:&Path, Name:&str, Value:&Value) {

	JSON::Write::Fn(&Dir.join(Name), Value).expect("fixture write");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, RouteState};
