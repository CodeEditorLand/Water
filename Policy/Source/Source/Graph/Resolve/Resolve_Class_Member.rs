//! # Policy::Source::Graph::Resolve::Resolve_Class_Member: Resolve_Class_Member
//!
//! ## Contract
//!
//! - Leaf `Resolve::Resolve_Class_Member` of `Policy::Source::Graph`; the
//!   parent router contract applies.

pub(in crate::Source::Graph) fn Fn(
	Module_Path:&str,

	Class_Name:&str,

	Method:&str,

	Modules:&BBTreeMap<String, Module>,

	ReturnUsed:bool,

	Out:&mut Resolved,
) {

	let Some(Module) = Modules.get(Module_Path) else {
		return;
	};

	let Some(Class) = Module.Classes.get(Class_Name) else {
		return;
	};

	if Class.Methods.contains_key(Method) {
		Out.Edges.push((
			format!("{}#{}.{}", Module_Path, Class_Name, Method),

			ReturnUsed,
		));
	} else {
		Out.Unresolved
			.push(format!("Method_Missing: {}.{}", Class_Name, Method));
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
