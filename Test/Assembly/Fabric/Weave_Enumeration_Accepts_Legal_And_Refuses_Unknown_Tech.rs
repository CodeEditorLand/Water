//! # Water::Test::Assembly::Fabric::Weave_Enumeration_Accepts_Legal_And_Refuses_Unknown_Tech: Weave_Enumeration_Accepts_Legal_And_Refuses_Unknown_Tech
//!
//! ## Contract
//!
//! - Leaf `Fabric::Weave_Enumeration_Accepts_Legal_And_Refuses_Unknown_Tech` of
//!   `Water::Test::Assembly`; the parent router contract applies.

/// Asserts a legal tech selection enumerates and an unknown tech is refused.
#[test]
fn Fn() {

	let Fabric = crate::Support::Mini::Fn();

	let mut Selection = BBTreeMap::new();

	Selection.insert("A/Surface".into(), "JS".into());

	Selection.insert("B/Boundary".into(), "Node".into());

	Selection.insert("C/Surface".into(), "Node".into());

	Selection.insert("D/Capability".into(), "OS".into());

	assert!(Fabric::Enumerate::Fn(&Fabric, "R3", &Selection).is_ok());

	Selection.insert("A/Surface".into(), "Rust".into());

	assert_eq!(
		Fabric::Enumerate::Fn(&Fabric, "R3", &Selection).unwrap_err(),

		"Weave_Unknown_Tech:A/Surface:Rust"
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
