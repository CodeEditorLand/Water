//! # Policy::Source::Graph::Resolve::Resolve_Var_Type: Resolve_Var_Type
//!
//! ## Contract
//!
//! - Leaf `Resolve::Resolve_Var_Type` of `Policy::Source::Graph`; the parent
//!   router contract applies.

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
			Resolve_Import_Path::Fn as Resolve_Import_Path,
			Resolve_Type_Member::Fn as Resolve_Type_Member,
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

use self::Fn as Resolve_Var_Type;
