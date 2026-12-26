//! # Policy::Test::RouteRecord::Support::Write_Dictionary: Write_Dictionary

//! ## Contract
//!
//! - Leaf `Support::Write_Dictionary` of `Policy::Test::RouteRecord`; the
//!   parent router contract applies.

/// Writes the seven route-declared Node builtins into `<Out>/Dictionary.json`.
pub fn Fn(Out:&std::path::Path) {

	std::fs::write(
		Out.join("Dictionary.json"),

		serde_json::json!({ "surfaces": [
		"Node/fs",
		"Node/os",
		"Node/crypto",
		"Node/child_process",
		"Node/net",
		"Node/http",
		"Node/worker_threads",
	] })
		.to_string(),
	)
	.expect("write Dictionary.json");
}

use std::path::PathBuf;

use serde_json::Value;
