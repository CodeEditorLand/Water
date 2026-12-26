//! # Water::Test::Assembly::Support::Mini: Mini

//! ## Contract
//!
//! - Leaf `Support::Mini` of `Water::Test::Assembly`; the parent router
//!   contract applies.

/// A minimal fabric: four ports and two wires for the rule tests.
pub fn Fn() -> Fabric::Struct {

	let Port = vec![
		Port::Struct {
			ID:"A/Surface".into(),

			Role:Role::Enum::Surface,

			Transports:vec!["RPCProtocol".into()],

			Techs:vec!["JS".into()],

			In:vec![],

			Out:vec![],
		},

		Port::Struct {
			ID:"B/Boundary".into(),

			Role:Role::Enum::Boundary,

			Transports:vec!["RPCProtocol".into()],

			Techs:vec!["Node".into()],

			In:vec![],

			Out:vec![],
		},

		Port::Struct {
			ID:"C/Surface".into(),

			Role:Role::Enum::Surface,

			Transports:vec!["RPCProtocol".into()],

			Techs:vec!["Node".into()],

			In:vec![],

			Out:vec![],
		},

		Port::Struct {
			ID:"D/Capability".into(),

			Role:Role::Enum::Capability,

			Transports:vec!["RPCProtocol".into(), "InProcess".into()],

			Techs:vec!["OS".into()],

			In:vec![],

			Out:vec![],
		},
	];

	let Wire = vec![
		Wire::Struct {
			From:"A/Surface".into(),

			To:"B/Boundary".into(),

			Transports:vec!["RPCProtocol".into()],

			Atoms:vec![],

			Cost:1,
		},

		Wire::Struct {
			From:"B/Boundary".into(),

			To:"C/Surface".into(),

			Transports:vec!["RPCProtocol".into()],

			Atoms:vec![],

			Cost:1,
		},
	];

	Fabric::Struct { Port, Weave:Vec::new(), Wire }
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
