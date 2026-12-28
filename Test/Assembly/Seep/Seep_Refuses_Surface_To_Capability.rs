//! # Water::Test::Assembly::Seep::Seep_Refuses_Surface_To_Capability: Seep_Refuses_Surface_To_Capability
//!
//! ## Contract
//!
//! - Leaf `Seep::Seep_Refuses_Surface_To_Capability` of
//!   `Water::Test::Assembly`; the parent router contract applies.

/// Asserts surface-to-capability seep is refused without transport or host.
#[test]
fn Fn() {

	let Fabric = crate::Support::Mini::Fn();

	assert_eq!(
		Seep::Check::Fn(
			&Fabric,

			"A/Surface",

			"D/Capability",

			"InProcess",

			&["Pass"],

			"flow-1",

			0
		)
		.unwrap_err(),

		"Transport_Unavailable"
	);

	assert_eq!(
		Seep::Check::Fn(
			&Fabric,

			"A/Surface",

			"D/Capability",

			"RPCProtocol",

			&["Pass"],

			"flow-1",

			0,
		)
		.unwrap_err(),

		"Capability_Needs_Host"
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
