//! # Water::Test::Assembly::Layer::Layer_Chain_Orders_And_Refuses_Collision: Layer_Chain_Orders_And_Refuses_Collision
//!
//! ## Contract
//!
//! - Leaf `Layer::Layer_Chain_Orders_And_Refuses_Collision` of
//!   `Water::Test::Assembly`; the parent router contract applies.

/// Asserts layer chains order by precedence and refuse a duplicate precedence.
#[test]
fn Fn() {

	let Layer = vec![
		Layer::Struct {
			ID:"T#10/Guard".into(),

			Tile:"T".into(),

			Kind:LayerKind::Enum::Guard,

			Handler:"guard".into(),

			Precedence:10,

			When:"args.force != true".into(),

			State:"Active".into(),

			Why:"test".into(),

			Digest:String::new(),
		},

		Layer::Struct {
			ID:"T#5/Middleware".into(),

			Tile:"T".into(),

			Kind:LayerKind::Enum::Middleware,

			Handler:"trace".into(),

			Precedence:5,

			When:String::new(),

			State:"Active".into(),

			Why:"test".into(),

			Digest:String::new(),
		},
	];

	let Trace = Layer::Chain::Trace::Fn(&Layer).unwrap();

	assert_eq!(Trace.first().unwrap(), "enter:5:Middleware:trace");

	assert_eq!(Trace.last().unwrap(), "exit:5:Middleware:trace");

	assert_eq!(
		Layer::Chain::Fn::Fn(&vec![Layer[0].clone(), Layer[0].clone()])
			.unwrap_err(),

		"Precedence_Collision"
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
