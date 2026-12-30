//! # Water::Test::Assembly::Fabric::Strand_Enumerates_Paths: Strand_Enumerates_Paths
//!
//! ## Contract
//!
//! - Leaf `Fabric::Strand_Enumerates_Paths` of `Water::Test::Assembly`; the
//!   parent router contract applies.

/// Asserts strand enumeration finds the single path through the boundary.
#[test]
fn Fn() {

	let Strands = Fabric::Strand::Fn(
		&crate::Support::Mini::Fn(),

		"A/Surface",

		"C/Surface",

		8,
	);

	assert_eq!(Strands.len(), 1);

	assert_eq!(Strands[0], vec!["A/Surface", "B/Boundary", "C/Surface"]);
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
