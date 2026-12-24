//! # Policy::Source::Graph::Resolve::Resolve_Type_Member: Resolve_Type_Member
//!
//! ## Contract
//!
//! - Leaf `Resolve::Resolve_Type_Member` of `Policy::Source::Graph`; the parent router contract applies.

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
use crate::Source::Graph::Support::Proxy_Key::Fn as Proxy_Key;
use crate::Source::Graph::Support::Resolved_Type::Enum as Resolved_Type;
use crate::Source::Graph::Resolve::Resolve_Var_Type::Fn as Resolve_Var_Type;
use crate::Source::Graph::Support::Init_Is_Type::Fn as Init_Is_Type;
use crate::Source::Graph::Resolve::Resolve_Class::Fn as Resolve_Class;
use crate::Source::Graph::Resolve::Resolve_Function::Fn as Resolve_Function;
use crate::Source::Graph::Resolve::Resolve_Import_Path::Fn as Resolve_Import_Path;
use crate::Source::Graph::Support::Is_Builtin::Fn as Is_Builtin;
