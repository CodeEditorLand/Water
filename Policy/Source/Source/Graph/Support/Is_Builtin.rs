//! # Policy::Source::Graph::Support::Is_Builtin: Is_Builtin
//!
//! ## Contract
//!
//! - Leaf `Support::Is_Builtin` of `Policy::Source::Graph`; the parent router
//!   contract applies.

pub(in crate::Source::Graph) fn Fn(Name:&str) -> bool {

	matches!(
		Name,

		"Promise"
			| "Object"
			| "Array"
			| "String"
			| "Number"
			| "Boolean"
			| "Math"
			| "JSON"
			| "Error"
			| "TypeError"
			| "RangeError"
			| "SyntaxError"
			| "Map"
			| "Set"
			| "WeakMap"
			| "WeakSet"
			| "RegExp"
			| "Date"
			| "Symbol"
			| "BigInt"
			| "parseInt"
			| "parseFloat"
			| "isNaN"
			| "isFinite"
			| "encodeURI"
			| "encodeURIComponent"
			| "decodeURI"
			| "decodeURIComponent"
			| "setTimeout"
			| "clearTimeout"
			| "setInterval"
			| "clearInterval"
			| "queueMicrotask"
			| "structuredClone"
			| "require"
			| "console"
			| "super"
			| "this"
	)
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
			Proxy_Key::Fn as Proxy_Key,
			Resolved::Struct as Resolved,
			Resolved_Type::Enum as Resolved_Type,
		},
	},
};
