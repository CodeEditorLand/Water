//! # Water::Test::Assembly::Wafer::Clone_On_Reentry_Creates_Child_Wafer_And_Refuses_Over_Depth: Clone_On_Reentry_Creates_Child_Wafer_And_Refuses_Over_Depth
//!
//! ## Contract
//!
//! - Leaf `Wafer::Clone_On_Reentry_Creates_Child_Wafer_And_Refuses_Over_Depth`
//!   of `Water::Test::Assembly`; the parent router contract applies.

/// Asserts wafer clone creates a child with the parent link and refuses depth
/// zero or above the limit.
#[test]
fn Fn() {

	let Base = Wafer::Transition::Fn(
		&Wafer::Struct::New("R3", "Node/fs/readFileSync"),

		"Observe",

		"loop",
	)
	.unwrap();

	let Child = Wafer::Clone::Fn(&Base, 1, "flow-1", 8).unwrap();

	assert_eq!(Child.ID, "R3/Node/fs/readFileSync@1");

	assert_eq!(Child.Parent.as_deref(), Some("R3/Node/fs/readFileSync"));

	assert_eq!(Child.Depth, 1);

	assert_eq!(Child.Flow, "flow-1");

	assert_eq!(Child.State, State::Enum::Observed);

	assert_eq!(Child.Digest.len(), 64);

	assert_eq!(
		Wafer::Clone::Fn(&Base, 0, "flow-1", 8).unwrap_err(),

		"Depth_Exceeded"
	);

	assert_eq!(
		Wafer::Clone::Fn(&Base, 9, "flow-1", 8).unwrap_err(),

		"Depth_Exceeded"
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
