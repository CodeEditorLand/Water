//! # Policy::Source::Graph::Builder::Index_Commands: Index_Commands
//!
//! ## Contract
//!
//! - Leaf `Builder::Index_Commands` of `Policy::Source::Graph`; the parent router contract applies.

impl Struct {
	pub(in crate::Source::Graph) fn Index_Commands(&mut self) {
		let Commands = self.Commands.clone();

		for Registration in Commands {
			let Command_Node = format!("Command:{}", Registration.ID);

			self.Graph.Symbols.insert(
				Command_Node.clone(),
				Symbol {
					ID:Command_Node.clone(),
					Module:Registration.Module.clone(),
					Name:format!("Command:{}", Registration.ID),
					Class:None,
				},
			);

			self.Node_Module
				.insert(Command_Node.clone(), Registration.Module.clone());

			self.Node_Class.insert(Command_Node.clone(), None);

			let Handler_Node = match Registration.Handler {
				Command_Handler::Inline(Function) => {
					let ID = format!(
						"{}#Command:{}",
						Registration.Module, Registration.ID
					);

					let mut Function = Function;

					Function.Name = format!("Command:{}", Registration.ID);

					self.All_Functions.insert(ID.clone(), Function);

					self.Node_Module
						.insert(ID.clone(), Registration.Module.clone());

					self.Node_Class.insert(ID.clone(), None);

					self.Graph.Symbols.insert(
						ID.clone(),
						Symbol {
							ID:ID.clone(),
							Module:Registration.Module.clone(),
							Name:format!("Command:{}", Registration.ID),
							Class:None,
						},
					);

					Some(ID)
				},

				Command_Handler::Named(Name) => {
					let ID = format!("{}#{}", Registration.Module, Name);

					if self.All_Functions.contains_key(&ID) {
						Some(ID)
					} else {
						self.Graph
							.Unresolved
							.entry(Command_Node.clone())
							.or_default()
							.insert(format!(
								"Command_Handler_Missing: {} -> {}",
								Registration.ID, Name
							));

						None
					}
				},
			};

			if let Some(Handler_Node) = Handler_Node {
				self.Graph
					.Command_Handlers
					.insert(Registration.ID.clone(), Handler_Node.clone());

				self.Add_Edge(&Command_Node, &Handler_Node, true, "Static");
			}
		}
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
use crate::Source::Graph::Resolve::Resolve_Type_Member::Fn as Resolve_Type_Member;
use crate::Source::Graph::Support::Proxy_Key::Fn as Proxy_Key;
use crate::Source::Graph::Support::Resolved_Type::Enum as Resolved_Type;
use crate::Source::Graph::Resolve::Resolve_Var_Type::Fn as Resolve_Var_Type;
use crate::Source::Graph::Support::Init_Is_Type::Fn as Init_Is_Type;
use crate::Source::Graph::Resolve::Resolve_Class::Fn as Resolve_Class;
use crate::Source::Graph::Resolve::Resolve_Function::Fn as Resolve_Function;
use crate::Source::Graph::Resolve::Resolve_Import_Path::Fn as Resolve_Import_Path;
use crate::Source::Graph::Support::Is_Builtin::Fn as Is_Builtin;
use super::Struct;
