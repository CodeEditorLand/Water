//! # Policy::Source::Graph::Resolve::Resolve_Class: Resolve_Class
//!
//! ## Contract
//!
//! - Leaf `Resolve::Resolve_Class` of `Policy::Source::Graph`; the parent
//!   router contract applies.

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

use self::Fn as Resolve_Class;
