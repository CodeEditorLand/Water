//! # Parity::Test::Parity::Support::Surfaces::Receipts: Receipts

//! ## Contract
//!
//! - Leaf `Support::Surfaces::Receipts` of `Parity::Test::Parity`; the parent router contract applies.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use ::Parity::Parity;

use Hosted::JSON;

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;

/// Sorted snapshot of every file under `<Dir>/receipts` (relative path, text).
pub fn Fn(Dir:&Path) -> Vec<(String, String)> {
	let Root = Dir.join("receipts");

	let mut Out:Vec<(String, String)> = Vec::new();

	if !Root.is_dir() {
		return Out;
	}

	let mut Entries:Vec<_> = std::fs::read_dir(&Root)
		.expect("read receipts")
		.flatten()
		.map(|Entry| Entry.path())
		.collect();

	Entries.sort();

	for Path in Entries {
		if Path.is_file() {
			Out.push((
				Path.strip_prefix(&Root)
					.expect("strip receipts root")
					.to_string_lossy()
					.to_string(),
				std::fs::read_to_string(&Path).expect("read receipt"),
			));
		}
	}

	Out
}
