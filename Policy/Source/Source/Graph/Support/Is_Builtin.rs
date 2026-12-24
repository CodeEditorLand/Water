//! # Policy::Source::Graph::Support::Is_Builtin: Is_Builtin
//!
//! ## Contract
//!
//! - Leaf `Support::Is_Builtin` of `Policy::Source::Graph`; the parent router contract applies.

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
use crate::Source::Graph::Resolve::Resolve_Import_Path::Fn as Resolve_Import_Path;
