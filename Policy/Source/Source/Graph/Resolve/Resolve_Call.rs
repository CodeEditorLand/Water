//! # Policy::Source::Graph::Resolve::Resolve_Call: Resolve_Call
//!
//! ## Contract
//!
//! - Leaf `Resolve::Resolve_Call` of `Policy::Source::Graph`; the parent router contract applies.

pub(in crate::Source::Graph) fn Fn(
	Module_Path:&str,

	Class_Name:Option<&str>,

	Function:&Function,

	Call:&Call,

	Modules:&BBTreeMap<String, Module>,

	Protocol:&Protocol,

	Command_Handlers:&BBTreeMap<String, String>,

	Namespaces:&BBTreeMap<String, BBTreeSet<String>>,
) -> Resolved {
	let mut Out = Resolved::default();

	let Target = Call.Target.as_str();

	let Segments:Vec<&str> = Target.split('.').collect();

	if Segments.is_empty() {
		return Out;
	}

	// Command-target edge: executeCommand('<literal>', ...).
	if Call.Method == "executeCommand" {
		if let Some(Command_Id) = &Call.First_Arg_String {
			if Command_Handlers.contains_key(Command_Id) {
				Out.Edges
					.push((format!("Command:{}", Command_Id), Call.ReturnUsed));
			} else {
				Out.Unresolved.push(format!("Command_Missing: {}", Command_Id));
			}
		}
	}

	let Root = Segments[0];

	// Chained service accessor call:
	// `accessor.get(IQuickInputService).pick(...)`.
	if let Some(Interface) = &Call.Service_Interface {
		if let Some(Channel) = Rules::Service_Channel::Fn(Interface) {
			let Node = format!("Workbench/{}/{}", Channel, Call.Method);

			Out.Edges.push((Node, Call.ReturnUsed));

			Out.Pseudo_Host = Some(Host_Method {
				Channel:Channel.to_string(),

				Method:Call.Method.clone(),

				..Host_Method::default()
			});
		}

		return Out;
	}

	let Some(Module) = Modules.get(Module_Path) else {
		return Out;
	};

	if Root == "this" {
		if Segments.len() >= 3 {
			let Field = Segments[1];

			let Field_Key = format!("this.{}", Field);

			let Method = Segments[2];

			if let Some(Key) =
				Proxy_Key(Module_Path, Class_Name, Function, Module, &Field_Key)
			{
				Resolve_Host(Key, Method, Protocol, Call.ReturnUsed, &mut Out);

				return Out;
			}

			let Field_Name = Field.trim_start_matches('#');

			if let Some(Type_Name) = Class_Name.and_then(|Class_Name| {
				Module
					.Classes
					.get(Class_Name)
					.and_then(|Class| Class.Field_Types.get(Field_Name))
					.cloned()
			}) {
				Resolve_Type_Member(
					Module_Path,
					&Type_Name,
					Method,
					Modules,
					Call.ReturnUsed,
					&mut Out,
				);

				return Out;
			}

			Out.Unresolved
				.push(format!("Proxy_Binding_Missing: {}", Field_Key));

			return Out;
		}

		if Segments.len() == 2 {
			let Method = Segments[1];

			if let Some(Class_Name) = Class_Name {
				if Module
					.Classes
					.get(Class_Name)
					.is_some_and(|Class| Class.Methods.contains_key(Method))
				{
					Out.Edges.push((
						format!("{}#{}.{}", Module_Path, Class_Name, Method),
						Call.ReturnUsed,
					));
				}
			}

			return Out;
		}

		return Out;
	}

	if Segments.len() == 1 {
		// Unqualified call: local function, imported function, or unresolved.
		let Name = Root;

		if Module.Functions.contains_key(Name) {
			Out.Edges
				.push((format!("{}#{}", Module_Path, Name), Call.ReturnUsed));

			return Out;
		}

		if let Some(Import) = Module.Imports.get(Name) {
			if let Some(Target_Path) =
				Resolve_Import_Path(Module_Path, &Import.Source)
			{
				if let Some(Target) = Modules.get(&Target_Path) {
					if !Import.Namespace
						&& Target.Functions.contains_key(&Import.Imported)
					{
						Out.Edges.push((
							format!("{}#{}", Target_Path, Import.Imported),
							Call.ReturnUsed,
						));
					} else if !Import.Namespace {
						Out.Unresolved.push(format!(
							"Import_Unresolved: {}#{}",
							Import.Source, Import.Imported
						));
					}
				}
			}

			return Out;
		}

		if Function.Params.iter().any(|Param| Param == Name)
			|| Is_Builtin(Name)
			|| Module.Vars.contains_key(Name)
			|| Function.Var_Types.contains_key(Name)
		{
			return Out;
		}

		Out.Unresolved.push(format!("Call_Unresolved: {}", Target));

		return Out;
	}

	// Member call: root.method or root.a.b.
	let Method = Segments[Segments.len() - 1];

	// API namespace call inside `extHost.api.impl.ts` (e.g.
	// `workspace.openTextDocument(...)`).
	if Segments.len() == 2 {
		if let Some(Methods) = Namespaces.get(Root) {
			if Methods.contains(Method) {
				Out.Edges.push((
					format!("VSCodeAPI/{}/{}", Root, Method),
					Call.ReturnUsed,
				));

				return Out;
			}

			Out.Unresolved
				.push(format!("Surface_Missing: {}.{}", Root, Method));

			return Out;
		}
	}

	// Lexical proxy binding on the root identifier (`proxy.$show(...)`).
	if let Some(Key) =
		Proxy_Key(Module_Path, Class_Name, Function, Module, Root)
	{
		Resolve_Host(Key, Method, Protocol, Call.ReturnUsed, &mut Out);

		return Out;
	}

	// Receiver variable resolved to a class instance or service interface.
	let Var_Init =
		Function.Var_Types.get(Root).or_else(|| Module.Vars.get(Root));

	if let Some(Var_Init) = Var_Init {
		match Resolve_Var_Type(Module_Path, Var_Init, Modules, 0) {
			Some(Resolved_Type::Instance(Target_Path, Target_Class)) => {
				Resolve_Class_Member(
					&Target_Path,
					&Target_Class,
					Method,
					Modules,
					Call.ReturnUsed,
					&mut Out,
				);

				return Out;
			},

			Some(Resolved_Type::Service(Interface)) => {
				if let Some(Channel) = Rules::Service_Channel::Fn(&Interface) {
					Out.Edges.push((
						format!("Workbench/{}/{}", Channel, Method),
						Call.ReturnUsed,
					));

					Out.Pseudo_Host = Some(Host_Method {
						Channel:Channel.to_string(),

						Method:Method.to_string(),

						..Host_Method::default()
					});
				}

				return Out;
			},

			None => {},
		}
	}

	// Named import used as a class/namespace member.
	if let Some(Import) = Module.Imports.get(Root) {
		if let Some(Target_Path) =
			Resolve_Import_Path(Module_Path, &Import.Source)
		{
			if let Some(Target) = Modules.get(&Target_Path) {
				if Import.Namespace {
					if Target.Functions.contains_key(Method) {
						Out.Edges.push((
							format!("{}#{}", Target_Path, Method),
							Call.ReturnUsed,
						));
					}

					return Out;
				}

				if Target.Classes.contains_key(&Import.Imported) {
					Resolve_Class_Member(
						&Target_Path,
						&Import.Imported,
						Method,
						Modules,
						Call.ReturnUsed,
						&mut Out,
					);
				}

				return Out;
			}
		}

		return Out;
	}

	// Unknown receiver: skip globals, parameters and known locals.
	if Is_Builtin(Root)
		|| Function.Params.iter().any(|Param| Param == Root)
		|| Function.Var_Types.contains_key(Root)
		|| Module.Vars.contains_key(Root)
	{
		return Out;
	}

	Out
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
use crate::Source::Graph::Support::Is_Builtin::Fn as Is_Builtin;
