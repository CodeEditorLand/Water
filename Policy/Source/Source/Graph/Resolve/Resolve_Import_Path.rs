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
use Schema::Schema::Protocol::Shape::Host_Method::Struct as Host_Method;
use Schema::Schema::Protocol::Struct as Protocol;
use crate::Rules;
use crate::Contract::Model::Structure::Edge::Struct as Edge;
use crate::Contract::Model::Structure::Graph::Struct as Graph;
use crate::Contract::Model::Structure::Input_Digest::Struct as Input_Digest;
use crate::Contract::Model::Structure::Symbol::Struct as Symbol;
use crate::Parse::Module::Data::Call::Struct as Call;
use crate::Parse::Module::Data::Class::Struct as Class;
use crate::Parse::Module::Data::Command_Handler::Enum as Command_Handler;
use crate::Parse::Module::Data::Command_Registration::Struct as Command_Registration;
use crate::Parse::Module::Data::Function::Struct as Function;
use crate::Parse::Module::Data::Module::Struct as Module;
use crate::Parse::Module::Data::Var_Init::Enum as Var_Init;
use crate::Source::Graph::Input::Struct as Input;
use crate::Source::Graph::Support::Resolved::Struct as Resolved;
use crate::Source::Graph::Build::Fn as Build;
use crate::Source::Graph::Builder::Struct as Builder;
use crate::Source::Graph::Resolve::Resolve_Call::Fn as Resolve_Call;
use crate::Source::Graph::Resolve::Resolve_Host::Fn as Resolve_Host;
use crate::Source::Graph::Resolve::Resolve_Class_Member::Fn as Resolve_Class_Member;
use crate::Source::Graph::Resolve::Resolve_Type_Member::Fn as Resolve_Type_Member;
use crate::Source::Graph::Support::Proxy_Key::Fn as Proxy_Key;
use crate::Source::Graph::Support::Resolved_Type::Enum as Resolved_Type;
use crate::Source::Graph::Resolve::Resolve_Var_Type::Fn as Resolve_Var_Type;
use crate::Source::Graph::Support::Init_Is_Type::Fn as Init_Is_Type;
use crate::Source::Graph::Resolve::Resolve_Class::Fn as Resolve_Class;
use crate::Source::Graph::Resolve::Resolve_Function::Fn as Resolve_Function;
use crate::Source::Graph::Support::Is_Builtin::Fn as Is_Builtin;
