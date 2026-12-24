//! # Flow::Test::Flow::Generated::Docs_Generates_Numbers_Without_Pointers: Docs_Generates_Numbers_Without_Pointers
//!
//! ## Contract
//!
//! - Leaf `Generated::Docs_Generates_Numbers_Without_Pointers` of `Flow::Test::Flow`; the parent router contract applies.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use ::Flow::{Flow, Selfcheck};

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;

/// Proves generated goals contain flow, coverage and parity numbers without
/// file pointers.
#[test]
fn Fn() {
	let (_Root, Editor, Dir) = crate::Support::Tree::Fn();

	Flow::Entry::Fn::Fn(&Editor, &Dir, 3).expect("flow");

	let DocsDir = Dir.join("docs");

	let Value = Flow::Docs::Fn(&Dir, &DocsDir).expect("docs");

	let Text = Value.get("text").and_then(Value::as_str).expect("text");

	assert!(DocsDir.join("GOALS.md").is_file());

	assert!(Text.contains("declared: 30"), "{Text}");

	assert!(Text.contains("observed: 2"), "{Text}");

	assert!(Text.contains("match: 2"), "{Text}");

	assert!(Text.contains("unexercised: 13"), "{Text}");

	assert!(!Text.contains(".json"), "no file pointers: {Text}");

	assert!(
		!Text.contains(&Dir.display().to_string()),
		"no absolute paths: {Text}"
	);

	assert_eq!(
		JSON::Read::Fn(&DocsDir.join("GOALS.md")).ok().and_then(|_| Some(())),
		None,
		"GOALS.md is Markdown, not JSON"
	);
}
