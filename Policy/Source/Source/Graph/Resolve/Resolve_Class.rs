//! # Policy::Source::Graph::Resolve::Resolve_Class: Resolve_Class
//!
//! ## Contract
//!
//! - Leaf `Resolve::Resolve_Class` of `Policy::Source::Graph`; the parent router contract applies.

pub(in crate::Source::Graph) fn Fn(
	Module_Path:&str,

	Name:&str,

	Modules:&BBTreeMap<String, Module>,

	Depth:usize,
) -> Option<(String, String)> {
	if Depth > 8 {
		return None;
	}

	let Module = Modules.get(Module_Path)?;

	if Module.Classes.contains_key(Name) {
		return Some((Module_Path.to_string(), Name.to_string()));
	}

	if let Some(Extends) = Module.Interfaces.get(Name) {
		for Parent in Extends {
			if let Some(Found) =
				Resolve_Class(Module_Path, Parent, Modules, Depth + 1)
			{
				return Some(Found);
			}
		}
	}

	if let Some(Import) = Module.Imports.get(Name) {
		if !Import.Namespace {
			if let Some(Target_Path) =
				Resolve_Import_Path(Module_Path, &Import.Source)
			{
				if Modules.contains_key(&Target_Path) {
					if let Some(Found) = Resolve_Class(
						&Target_Path,
						&Import.Imported,
						Modules,
						Depth + 1,
					) {
						return Some(Found);
					}
				}
			}
		}
	}

	None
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
use crate::Source::Graph::Resolve::Resolve_Function::Fn as Resolve_Function;
use crate::Source::Graph::Resolve::Resolve_Import_Path::Fn as Resolve_Import_Path;
use crate::Source::Graph::Support::Is_Builtin::Fn as Is_Builtin;
use self::Fn as Resolve_Class;
