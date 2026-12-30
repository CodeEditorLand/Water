//! # Policy::Source::Graph::Resolve::Resolve_Host: Resolve_Host
//!
//! ## Contract
//!
//! - Leaf `Resolve::Resolve_Host` of `Policy::Source::Graph`; the parent router
//!   contract applies.

pub(in crate::Source::Graph) fn Fn(
	Context_Key:String,

	Method:&str,

	Protocol:&Protocol,

	ReturnUsed:bool,

	Out:&mut Resolved,
) {

	let Canonical = Protocol
		.Aliases
		.get(&Context_Key)
		.cloned()
		.unwrap_or_else(|| Context_Key.clone());

	let Some(Channel) = Protocol.Channels.get(&Canonical) else {
		Out.Unresolved.push(format!("Host_Channel_Missing: {}", Context_Key));

		return;
	};

	if !Channel.Methods.contains_key(Method) {
		Out.Unresolved
			.push(format!("Host_Method_Missing: {}.{}", Canonical, Method));

		return;
	}

	Out.Edges
		.push((format!("ExtHostRPC/{}/{}", Canonical, Method), ReturnUsed));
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
