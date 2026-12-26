//! # Water::Test::Assembly::Seep::Seep_Accepts_Surface_To_Boundary: Seep_Accepts_Surface_To_Boundary
//!
//! ## Contract
//!
//! - Leaf `Seep::Seep_Accepts_Surface_To_Boundary` of `Water::Test::Assembly`;
//!   the parent router contract applies.

/// Asserts surface-to-boundary seep yields a request row with a 64-char
/// digest.
#[test]
fn Fn() {

	let Row = Seep::Check::Fn(
		&crate::Support::Mini::Fn(),

		"A/Surface",

		"B/Boundary",

		"RPCProtocol",

		&["Encode", "Trace"],

		"flow-1",

		0,
	)
	.unwrap();

	assert_eq!(Row.Direction, "request");

	assert_eq!(Row.Digest.len(), 64);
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
