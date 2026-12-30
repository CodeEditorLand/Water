//! # Water::Test::Assembly::Promoter::Promoter_Classify_Matches_Prefix_And_Falls_Back_To_Semantic: Promoter_Classify_Matches_Prefix_And_Falls_Back_To_Semantic
//!
//! ## Contract
//!
//! - Leaf `Promoter::Promoter_Classify_Matches_Prefix_And_Falls_Back_To_Semantic` of `Water::Test::Assembly`; the parent router contract applies.

/// Asserts promoter classification matches prefix rules and falls back to
/// semantic for `openTextDocument`.
#[test]
fn Fn() {

	let Rules = Promoter::Load::Defaults::Fn();

	assert_eq!(
		Promoter::Classify::Fn(&Rules, "Node/fs/readFileSync").Class,

		"mechanical"
	);

	assert_eq!(
		Promoter::Classify::Fn(&Rules, "ExtHostRPC/MainThreadCommandsShape")
			.Class,

		"mechanical"
	);

	assert_eq!(
		Promoter::Classify::Fn(
			&Rules,

			"VSCodeAPI/window/showInformationMessage"
		)
		.Class,

		"mechanical"
	);

	assert_eq!(
		Promoter::Classify::Fn(&Rules, "VSCodeAPI/workspace/openTextDocument")
			.Class,

		"semantic"
	);
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use LibraryWater::{
	Example,
	Fabric,
	Layer,
	LayerKind,
	Port,
	Promoter,
	Repository,
	Role,
	Seep,
	Splash,
	State,
	Tile,
	VSCode,
	Wafer,
	Weave,
	Wire,
};

use Lexical::Lexeme::Token;

use Spatial::Path as SharedPath;
