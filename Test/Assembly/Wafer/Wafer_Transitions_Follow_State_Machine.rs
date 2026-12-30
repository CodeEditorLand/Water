//! # Water::Test::Assembly::Wafer::Wafer_Transitions_Follow_State_Machine: Wafer_Transitions_Follow_State_Machine
//!
//! ## Contract
//!
//! - Leaf `Wafer::Wafer_Transitions_Follow_State_Machine` of
//!   `Water::Test::Assembly`; the parent router contract applies.

/// Asserts wafer transitions follow Unbound -> Observed -> Bound -> Active ->
/// Retired -> Archived and refuse an invalid `Bind`.
#[test]
fn Fn() {

	let Tile = Wafer::Struct::New("R3", "A/Surface");

	assert_eq!(Tile.State, State::Enum::Unbound);

	let Active = Wafer::Transition::Fn(
		&Wafer::Transition::Fn(
			&Wafer::Transition::Fn(&Tile, "Observe", "loop").unwrap(),

			"Bind",

			"loop",
		)
		.unwrap(),

		"Activate",

		"loop",
	)
	.unwrap();

	assert_eq!(Active.State, State::Enum::Active);

	assert!(Wafer::Transition::Fn(&Active, "Bind", "loop").is_err());

	let Archived = Wafer::Transition::Fn(
		&Wafer::Transition::Fn(&Active, "Retire", "loop").unwrap(),

		"Archive",

		"loop",
	)
	.unwrap();

	assert_eq!(Archived.State, State::Enum::Archived);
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
