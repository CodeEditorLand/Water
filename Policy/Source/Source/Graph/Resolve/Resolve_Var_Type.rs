//! # Policy::Source::Graph::Resolve::Resolve_Var_Type: Resolve_Var_Type
//!
//! ## Contract
//!
//! - Leaf `Resolve::Resolve_Var_Type` of `Policy::Source::Graph`; the parent router contract applies.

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
use crate::Source::Graph::Support::Init_Is_Type::Fn as Init_Is_Type;
use crate::Source::Graph::Resolve::Resolve_Class::Fn as Resolve_Class;
use crate::Source::Graph::Resolve::Resolve_Function::Fn as Resolve_Function;
use crate::Source::Graph::Resolve::Resolve_Import_Path::Fn as Resolve_Import_Path;
use crate::Source::Graph::Support::Is_Builtin::Fn as Is_Builtin;
use self::Fn as Resolve_Var_Type;

pub(in crate::Source::Graph) fn Fn(
	Module_Path:&str,

	Init:&Var_Init,

	Modules:&BBTreeMap<String, Module>,

	Depth:usize,
) -> Option<Resolved_Type> {
	if Depth > 8 {
		return None;
	}

	match Init {
		Var_Init::New(Class) | Var_Init::Type(Class) => {
			if let Some((Target_Path, Target_Class)) =
				Resolve_Class(Module_Path, Class, Modules, 0)
			{
				Some(Resolved_Type::Instance(Target_Path, Target_Class))
			} else if Init_Is_Type(Init) {
				Some(Resolved_Type::Service(Class.clone()))
			} else {
				None
			}
		},

		Var_Init::Get(Interface) => {
			if let Some((Target_Path, Target_Class)) =
				Resolve_Class(Module_Path, Interface, Modules, 0)
			{
				Some(Resolved_Type::Instance(Target_Path, Target_Class))
			} else {
				Some(Resolved_Type::Service(Interface.clone()))
			}
		},

		Var_Init::Set(Inner) => {
			Resolve_Var_Type(Module_Path, Inner, Modules, Depth + 1)
		},

		Var_Init::Call(Function_Name) => {
			if let Some((Target_Path, Target_Name)) =
				Resolve_Function(Module_Path, Function_Name, Modules, Depth + 1)
			{
				if let Some(Target) = Modules.get(&Target_Path) {
					if let Some(Function) = Target.Functions.get(&Target_Name) {
						if let Some(Class) = &Function.Returns_New {
							if let Some((Class_Path, Class_Name)) =
								Resolve_Class(&Target_Path, Class, Modules, 0)
							{
								return Some(Resolved_Type::Instance(
									Class_Path, Class_Name,
								));
							}
						}
					}
				}
			}

			None
		},

		Var_Init::Proxy(_) => None,
	}
}
