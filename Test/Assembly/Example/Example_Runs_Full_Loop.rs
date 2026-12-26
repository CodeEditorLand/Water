//! # Water::Test::Assembly::Example::Example_Runs_Full_Loop: Example_Runs_Full_Loop
//!
//! ## Contract
//!
//! - Leaf `Example::Example_Runs_Full_Loop` of `Water::Test::Assembly`; the
//!   parent router contract applies.

/// Asserts the full Example loop reports expected counts and writes its tile
/// and clone files.
#[test]
fn Fn() {

	let Root =
		std::env::temp_dir().join(format!("WaterTest-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let Report = Example::Fn(&Root).unwrap();

	assert_eq!(Report.Tile, 4);

	assert_eq!(Report.Active, 1);

	assert_eq!(Report.Clone, 1);

	assert_eq!(Report.Gap, 3);

	assert_eq!(Report.Profile, 3);

	assert_eq!(Report.Events, 5);

	assert_eq!(Report.Receipt, 1);

	assert_eq!(Report.Layer, 2);

	assert_eq!(Report.Digest.len(), 64);

	assert!(
		Repository::Path::Fn::Fn(&Root, "R3", "Node/fs/readFileSync").exists()
	);

	assert!(
		Repository::Path::Clone::Fn(
			&Root,

			"R3",

			"VSCodeAPI/workspace/openTextDocument",

			1,
		)
		.exists()
	);

	assert!(
		Repository::Read::Fn(
			&Repository::Handle::Struct::New(&Root),

			"R3",

			"Node/fs/readFileSync"
		)
		.is_some()
	);

	let _ = std::fs::remove_dir_all(&Root);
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
