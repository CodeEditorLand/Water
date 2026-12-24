//! # Reverse::Test::Reverse::Support::Text::Snapshot: Snapshot

//! ## Contract
//!
//! - Leaf `Support::Text::Snapshot` of `Reverse::Test::Reverse`; the parent router contract applies.

/// Sorted snapshot of every file under `<Dir>/Reverse` (relative path, bytes).
pub fn Fn(Dir:&Path) -> Vec<(String, String)> {
	/// Walks `Dir` recursively, pushing `(relative path, text)` pairs.
	fn Visit(Base:&Path, Dir:&Path, Out:&mut Vec<(String, String)>) {
		let mut Entries:Vec<_> = std::fs::read_dir(Dir)
			.expect("read generated dir")
			.flatten()
			.map(|Entry| Entry.path())
			.collect();

		Entries.sort();

		for Path in Entries {
			if Path.is_dir() {
				Visit(Base, &Path, Out);
			} else {
				Out.push((
					Path.strip_prefix(Base)
						.expect("strip base")
						.to_string_lossy()
						.to_string(),
					std::fs::read_to_string(&Path).expect("read artifact"),
				));
			}
		}
	}

	let Root = Dir.join("Reverse");

	let mut Out:Vec<(String, String)> = Vec::new();

	Visit(&Root, &Root, &mut Out);

	Out
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::{Code, JSON};

use ::Reverse::{
	Identity::{
		Aliases,
		Callable,
		Declared,
		Gate,
		Normalize,
		Preferred,
		Status,
		Symbols,
		Union,
	},
	Reverse,
};

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;
