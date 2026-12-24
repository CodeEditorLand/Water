//! # LibraryExtension::Test::Synthetic::Synthetic::Synthetic_Emits_Comments_Controller_Call_Site_With_Disposal: Synthetic_Emits_Comments_Controller_Call_Site_With_Disposal
//!
//! ## Contract
//!
//! - Leaf `Synthetic::Synthetic_Emits_Comments_Controller_Call_Site_With_Disposal` of `LibraryExtension::Test::Synthetic`; the parent router contract applies.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};

use ::Schema::Schema::Shape::Model::Struct as Model;

#[test]
fn Fn() {
	let Model = ::Schema::Schema::Parse::Fn_With_API::Fn(
		&crate::Support::Path::Fixture_Features::Fn(),
		&crate::Support::Path::Fixture_ExtHost::Fn(),
		&crate::Support::Path::Fixture_VSCode_Dts::Fn(),
	)
	.expect("fixture schema with API parses");

	let Dir = tempfile::tempdir().expect("temp dir");

	let Dictionary = crate::Support::Fixture::Write_Dictionary::Fn(Dir.path());

	crate::Support::Fixture::Write_Policy::Fn(Dir.path());

	let Out = Dir.path().join("out");

	Synthetic::Fn::Fn(&Model, &Dictionary, &Out)
		.expect("synthetic package writes with API");

	let Extension_Text = std::fs::read_to_string(Out.join("extension.js"))
		.expect("read extension.js");

	crate::Support::Assert::Assert_Js_Parses::Fn(&Extension_Text);

	assert!(Extension_Text.contains("function __WaterSyntheticDispose("));

	assert!(
		Extension_Text
			.contains("VSCode.comments.createCommentController(\"\", \"\")"),
		"schema-derived comments call site missing"
	);

	assert!(Extension_Text.contains("__WaterSyntheticDispose(Controller);"));

	assert!(
		Extension_Text
			.contains("\"VSCodeAPI/comments/createCommentController\""),
		"exact comments surface missing"
	);

	assert!(Extension_Text.contains("__WaterSyntheticExtras"));

	assert!(Extension_Text.contains("Object.keys(__WaterSyntheticExtras)"));
}
