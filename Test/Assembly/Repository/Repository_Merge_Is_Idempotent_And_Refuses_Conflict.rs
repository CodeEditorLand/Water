//! # Water::Test::Assembly::Repository::Repository_Merge_Is_Idempotent_And_Refuses_Conflict: Repository_Merge_Is_Idempotent_And_Refuses_Conflict
//!
//! ## Contract
//!
//! - Leaf `Repository::Repository_Merge_Is_Idempotent_And_Refuses_Conflict` of
//!   `Water::Test::Assembly`; the parent router contract applies.

/// Asserts repository merge is idempotent for an equal row and refuses a
/// conflicting digest.
#[test]
fn Fn() {

	assert!(Repository::Merge::Fn(None, "row-a").unwrap());

	assert!(!Repository::Merge::Fn(Some("row-a"), "row-a").unwrap());

	assert_eq!(
		Repository::Merge::Fn(Some("row-a"), "row-b").unwrap_err(),

		"Digest_Conflict"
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
