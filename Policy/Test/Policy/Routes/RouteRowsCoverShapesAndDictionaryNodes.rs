//! # Policy::Test::Policy::Routes::RouteRowsCoverShapesAndDictionaryNodes: RouteRowsCoverShapesAndDictionaryNodes
//!
//! ## Contract
//!
//! - Leaf `Routes::RouteRowsCoverShapesAndDictionaryNodes` of
//!   `Policy::Test::Policy`; the parent router contract applies.

#[test]
fn Fn() {

	let Out = tempfile::tempdir().expect("temp out");

	crate::Support::Write_Dictionary::Fn(Out.path());

	let Value = Policy::Policy::Fn(&crate::Support::Editor::Fn(), Out.path())
		.expect("policy");

	let Surfaces = Value["surfaces"].as_array().expect("surfaces array");

	let Names:Vec<&str> =
		Surfaces.iter().filter_map(|Row| Row["Surface"].as_str()).collect();

	assert!(Names.windows(2).all(|Pair| Pair[0] < Pair[1]));

	let Shape = crate::Support::Surface::Fn(
		&Value,

		"ExtHostRPC/ExtHostAuthenticationShape",
	);

	assert_eq!(Shape["Effect"].as_str(), Some("Read"));

	assert_eq!(Shape["Strategy"].as_str(), Some("Fuzz"));

	assert_eq!(Shape["Skip"].as_bool(), Some(false));

	assert_eq!(
		Shape["Witness"],

		serde_json::json!(["ExtHostRPC/ExtHostAuthenticationShape"])
	);

	let Node = crate::Support::Surface::Fn(&Value, "Node/fs");

	assert_eq!(Node["Effect"].as_str(), Some("Read"));

	assert_eq!(Node["Strategy"].as_str(), Some("Fuzz"));

	assert_eq!(Node["Skip"].as_bool(), Some(false));

	assert_eq!(Node["Witness"], serde_json::json!(["Node/fs"]));

	assert!(
		!Shape["Reason"].as_str().unwrap_or("").is_empty(),

		"route row reason must be non-empty"
	);

	assert!(
		!Node["Reason"].as_str().unwrap_or("").is_empty(),

		"node row reason must be non-empty"
	);
}

use std::path::{Path, PathBuf};

use serde_json::Value;
