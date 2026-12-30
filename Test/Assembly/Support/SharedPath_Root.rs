//! # Water::Test::Assembly::Support::SharedPath_Root: SharedPath_Root

//! ## Contract
//!
//! - Leaf `Support::SharedPath_Root` of `Water::Test::Assembly`; the parent
//!   router contract applies.

/// A root outside `/tmp/water-root` for the non-relative path assertion.
pub fn Fn() -> &'static std::path::Path { std::path::Path::new("/elsewhere") }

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
