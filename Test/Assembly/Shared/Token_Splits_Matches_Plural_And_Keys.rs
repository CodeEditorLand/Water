//! # Water::Test::Assembly::Shared::Token_Splits_Matches_Plural_And_Keys: Token_Splits_Matches_Plural_And_Keys
//!
//! ## Contract
//!
//! - Leaf `Shared::Token_Splits_Matches_Plural_And_Keys` of
//!   `Water::Test::Assembly`; the parent router contract applies.

/// Asserts token splitting, plural-tolerant comparison and key extraction.
#[test]
fn Fn() {

	assert_eq!(
		Token::Tokens::Fn("openTextDocument"),

		vec!["open", "text", "document"]
	);

	assert_eq!(
		Token::Tokens::Fn("VSCodeAPI"),

		vec!["v", "s", "code", "a", "p", "i"]
	);

	assert!(Token::Same::Fn("lens", "lens"));

	assert!(Token::Same::Fn("lens", "lenses"));

	assert!(Token::Same::Fn("ranges", "range"));

	assert!(!Token::Same::Fn("lens", "range"));

	assert_eq!(Token::Key::Fn("ProvideDefinition"), "definition");

	assert_eq!(Token::Key::Fn("PrepareCallHierarchy"), "callhierarchy");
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
