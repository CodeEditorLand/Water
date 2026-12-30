//! # Policy::Test::Policy::Refuse::RefusesMissingSource: RefusesMissingSource
//!
//! ## Contract
//!
//! - Leaf `Refuse::RefusesMissingSource` of `Policy::Test::Policy`; the parent
//!   router contract applies.

#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp root");

	let Editor = Root.path().join("Editor");

	let Common = Editor.join("src/vs/workbench/api/common");

	std::fs::create_dir_all(&Common).expect("api common dir");

	std::fs::write(Common.join("extHost.api.impl.ts"), "export {};\n")
		.expect("api impl");

	let Out = Root.path().join("Out");

	let Error = Policy::Policy::Fn(&Editor, &Out)
		.expect_err("missing protocol source must refuse");

	assert!(
		Error.contains("Source_Missing")
			&& Error.contains("extHost.protocol.ts"),

		"unexpected refusal: {}",

		Error
	);

	let _ = Path::new(&Error);
}

use std::path::{Path, PathBuf};

use serde_json::Value;
