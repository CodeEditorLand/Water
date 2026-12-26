//! # Water::Test::Assembly::Shared::Shared_Path_Normalises_Relates_And_Slugs: Shared_Path_Normalises_Relates_And_Slugs
//!
//! ## Contract
//!
//! - Leaf `Shared::Shared_Path_Normalises_Relates_And_Slugs` of
//!   `Water::Test::Assembly`; the parent router contract applies.

/// Asserts shared path helpers normalise, relate, strip suffixes and slug.
#[test]
fn Fn() {

	let Root = std::path::Path::new("/tmp/water-root");

	let File = Root.join("Configuration").join("Source").join("Map.rs");

	assert_eq!(
		SharedPath::Relative::Fn(Root, &File).as_deref(),

		Some("Configuration/Source/Map.rs")
	);

	assert_eq!(
		SharedPath::Relative::Fn(crate::Support::SharedPath_Root::Fn(), &File),

		None
	);

	assert_eq!(
		SharedPath::Relative_Or::Fn(Root, &File),

		"Configuration/Source/Map.rs"
	);

	assert_eq!(SharedPath::Slash::Fn("a\\b.rs"), "a/b.rs");

	assert_eq!(SharedPath::Strip_Suffix::Fn("a/b.rs", ".rs"), "a/b");

	assert_eq!(
		SharedPath::Slug::Fn(
			"VSCodeAPI/workspace/openTextDocument",

			&['/', '.', '$']
		),

		"VSCodeAPI_workspace_openTextDocument"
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
