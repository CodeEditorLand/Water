//! # Policy::Source::Graph::Resolve::Resolve_Type_Member: Resolve_Type_Member
//!
//! ## Contract
//!
//! - Leaf `Resolve::Resolve_Type_Member` of `Policy::Source::Graph`; the parent
//!   router contract applies.

pub(in crate::Source::Graph) fn Fn(
	Module_Path:&str,

	Type_Name:&str,

	Method:&str,

	Modules:&BBTreeMap<String, Module>,

	ReturnUsed:bool,

	Out:&mut Resolved,
) {

	if let Some((Target_Path, Target_Class)) =
		Resolve_Class(Module_Path, Type_Name, Modules, 0)

	{
		Resolve_Class_Member(
			&Target_Path,

			&Target_Class,

			Method,

			Modules,

			ReturnUsed,

			Out,
		);
	} else if let Some(Channel) = Rules::Service_Channel::Fn(Type_Name) {
		Out.Edges
			.push((format!("Workbench/{}/{}", Channel, Method), ReturnUsed));

		Out.Pseudo_Host = Some(Host_Method {
			Channel:Channel.to_string(),

			Method:Method.to_string(),

			..Host_Method::default()
		});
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
