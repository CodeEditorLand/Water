//! # Policy::Source::Graph::Resolve::Resolve_Import_Path: Resolve_Import_Path
//!
//! ## Contract
//!
//! - `Resolve_Import_Path(<From_Module>, <Source>) -> Option<String>`: resolves
//!   a relative TypeScript import to a module path key.

pub fn Fn(From_Module:&str, Source:&str) -> Option<String> {

	if !Source.starts_with('.') {
		return None;
	}

	let Directory = From_Module
		.rsplit_once('/')
		.map(|(Directory, _)| Directory)
		.unwrap_or("");

	let mut Parts:Vec<&str> =
		Directory.split('/').filter(|Segment| !Segment.is_empty()).collect();

	for Segment in Source.split('/') {
		match Segment {
			"." | "" => {},

			".." => {
				Parts.pop();
			},

			Other => Parts.push(Other),
		}
	}

	let mut Path = Parts.join("/");

	if let Some(Stripped) = Path.strip_suffix(".js") {
		Path = format!("{}.ts", Stripped);
	} else if let Some(Stripped) = Path.strip_suffix(".mjs") {
		Path = format!("{}.mts", Stripped);
	} else if !Path.ends_with(".ts") && !Path.ends_with(".mts") {
		Path.push_str(".ts");
	}

	Some(Path)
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
		Build::Fn as Build,
		Builder::Struct as Builder,
		Input::Struct as Input,
		Resolve::{
			Resolve_Call::Fn as Resolve_Call,
			Resolve_Class::Fn as Resolve_Class,
			Resolve_Class_Member::Fn as Resolve_Class_Member,
			Resolve_Function::Fn as Resolve_Function,
			Resolve_Host::Fn as Resolve_Host,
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
