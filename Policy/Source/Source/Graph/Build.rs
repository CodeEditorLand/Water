//! # Policy::Source::Graph::Build: Build
//!
//! ## Contract
//!
//! - `Build(<Input>) -> Result<Graph, String>`: resolves parsed modules and
//!   protocol into the merged graph model.

pub fn Fn(Input:Input) -> Result<Graph, String> {

	let mut Builder = Builder {
		Modules:Input.Modules,

		Protocol:Input.Protocol,

		Commands:Input.Commands,

		All_Functions:BBTreeMap::new(),

		Node_Module:BBTreeMap::new(),

		Node_Class:BBTreeMap::new(),

		Namespaces:BBTreeMap::new(),

		Graph:Graph {
			Inputs:Input.Inputs,

			Source_Digest:Input.Source_Digest,

			Parser:Input.Parser,

			Editor_Commit:Input.Editor_Commit,

			..Graph::default()
		},
	};

	Builder.Index_Modules();

	Builder.Index_Commands();

	Builder.Resolve_All();

	Ok(Builder.Graph)
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use Schema::Schema::Protocol::{
	Shape::Host_Method::Struct as Host_Method,
	Struct as Protocol,
};

use crate::{
	Contract::Model::Structure::{
		Edge::Struct as Edge,
		Graph::Struct as Graph,
		Input_Digest::Struct as Input_Digest,
		Symbol::Struct as Symbol,
	},
	Parse::Module::Data::{
		Call::Struct as Call,
		Class::Struct as Class,
		Command_Handler::Enum as Command_Handler,
		Command_Registration::Struct as Command_Registration,
		Function::Struct as Function,
		Module::Struct as Module,
		Var_Init::Enum as Var_Init,
	},
	Rules,
	Source::Graph::{
		Builder::Struct as Builder,
		Input::Struct as Input,
		Resolve::{
			Resolve_Call::Fn as Resolve_Call,
			Resolve_Class::Fn as Resolve_Class,
			Resolve_Class_Member::Fn as Resolve_Class_Member,
			Resolve_Function::Fn as Resolve_Function,
			Resolve_Host::Fn as Resolve_Host,
			Resolve_Import_Path::Fn as Resolve_Import_Path,
			Resolve_Type_Member::Fn as Resolve_Type_Member,
			Resolve_Var_Type::Fn as Resolve_Var_Type,
		},
		Support::{
			Init_Is_Type::Fn as Init_Is_Type,
			Is_Builtin::Fn as Is_Builtin,
			Proxy_Key::Fn as Proxy_Key,
			Resolved::Struct as Resolved,
			Resolved_Type::Enum as Resolved_Type,
		},
	},
};
