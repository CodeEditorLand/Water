//! # Flow::Test::Flow::Generated::Revision_Resumes_And_Diffs_Surfaces: Revision_Resumes_And_Diffs_Surfaces
//!
//! ## Contract
//!
//! - Leaf `Generated::Revision_Resumes_And_Diffs_Surfaces` of `Flow::Test::Flow`; the parent router contract applies.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Selfcheck};

use Schema::Schema::Shape::Field::Struct as Field;

use Schema::Schema::Shape::Interface::Struct as Interface;

use Schema::Schema::Shape::Method::Struct as Method;

use Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use Schema::Schema::Shape::Model::Struct as Model;

/// Proves the incremental revision record resumes on an unchanged tree and
/// reports added surfaces when the stored revision is missing one.
#[test]
fn Fn() {
	let (_Root, Editor, Dir) = crate::Support::Tree::Fn();

	Flow::Flow::Entry::Fn::Fn(&Editor, &Dir, 3).expect("first flow");

	let Latest = Dir.join("revisions/Latest.json");

	assert!(Latest.is_file(), "revision record missing");

	let First = JSON::Read::Fn(&Latest).expect("revision parses");

	let Second = Flow::Flow::Entry::Fn::Fn(&Editor, &Dir, 3).expect("second flow");

	assert_eq!(
		Second.pointer("/revision/resumed").and_then(Value::as_bool),
		Some(true),
		"unchanged tree must resume from the last revision"
	);

	assert_eq!(
		Second.pointer("/revision/fileSha").and_then(Value::as_str),
		Some(
			First
				.get("fileSha")
				.and_then(Value::as_str)
				.expect("fileSha")
				.to_string()
				.as_str()
		)
	);

	let Mutated = JSON::Read::Fn(&Latest).expect("revision parses");

	let mut Map = Mutated.get("surfaces").cloned().expect("surfaces");

	Map.as_object_mut()
		.expect("surfaces object")
		.remove("VSCodeAPI/languages/registerHoverProvider");

	JSON::Write::Fn(
		&Latest,
		&json!({
			"fileSha": Mutated.get("fileSha").cloned().unwrap_or_default(),
			"modelRevision": Mutated.get("modelRevision").cloned().unwrap_or_default(),
			"parserVersion": Mutated.get("parserVersion").cloned().unwrap_or_default(),
			"surfaces": Map,
		}),
	)
	.expect("write mutated revision");

	let Check = Flow::Flow::Revision::Check::Fn(&Editor, &Dir).expect("revision check");

	assert!(
		Check
			.get("added")
			.and_then(Value::as_array)
			.expect("added array")
			.iter()
			.any(|Item| {
				Item.as_str()
					== Some("VSCodeAPI/languages/registerHoverProvider")
			}),
		"removed surface must appear as added: {Check}"
	);

	assert_eq!(
		Check.get("resumed").and_then(Value::as_bool),
		Some(false),
		"different surface map is not a resume"
	);
}
