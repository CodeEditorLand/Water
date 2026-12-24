//! # Flow::Test::Flow::Fixpoint::Live_Refuses_When_Probe_Is_Missing: Live_Refuses_When_Probe_Is_Missing
//!
//! ## Contract
//!
//! - Leaf `Fixpoint::Live_Refuses_When_Probe_Is_Missing` of `Flow::Test::Flow`; the parent router contract applies.

/// Proves `Flow::Entry::Live_Probe::Fn` refuses a missing default or explicit probe with
/// `Probe_Missing:<path>` and writes no `Flow.json`.
#[test]
fn Fn() {
	let (_Root, Editor, Dir) = crate::Support::Tree::Fn();

	let Expected = Dir.join("debug").join("probe.node");

	let Error = Flow::Entry::Live_Probe::Fn(&Editor, &Dir, 2, "")
		.expect_err("live flow must refuse without a probe");

	assert!(
		Error.contains("Probe_Missing:"),
		"expected typed Probe_Missing error: {Error}"
	);

	assert!(
		Error.contains(&Expected.display().to_string()),
		"expected missing probe path {}: {Error}",
		Expected.display()
	);

	let Explicit = Dir.join("absent").join("probe.node");

	let Error = Flow::Entry::Live_Probe::Fn(&Editor, &Dir, 2, &Explicit.to_string_lossy())
		.expect_err("live flow must refuse an explicit missing probe");

	assert!(
		Error.contains(&format!("Probe_Missing:{}", Explicit.display())),
		"expected explicit probe path: {Error}"
	);

	assert!(
		!Dir.join("Flow.json").is_file(),
		"probe refusal must happen before writing Flow.json"
	);
}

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
