//! # Policy::Source::Graph::Support::Proxy_Key: Proxy_Key
//!
//! ## Contract
//!
//! - Leaf `Support::Proxy_Key` of `Policy::Source::Graph`; the parent router
//!   contract applies.

pub(in crate::Source::Graph) fn Fn(
	Module_Path:&str,

	Class_Name:Option<&str>,

	Function:&Function,

	Module:&Module,

	Receiver:&str,
) -> Option<String> {

	if let Some(Key) = Function.Proxy_Bindings.get(Receiver) {
		return Some(Key.clone());
	}

	if let Some(Class_Name) = Class_Name {
		if let Some(Class) = Module.Classes.get(Class_Name) {
			if let Some(Key) = Class.Proxy_Bindings.get(Receiver) {
				return Some(Key.clone());
			}
		}
	}

	if let Some(Key) = Module.Proxy_Bindings.get(Receiver) {
		return Some(Key.clone());
	}

	if let Some(Var_Init::Proxy(Key)) = Function.Var_Types.get(Receiver) {
		return Some(Key.clone());
	}

	if let Some(Var_Init::Proxy(Key)) = Module.Vars.get(Receiver) {
		return Some(Key.clone());
	}

	let _ = Module_Path;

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
			Resolved::Struct as Resolved,
			Resolved_Type::Enum as Resolved_Type,
		},
	},
};
