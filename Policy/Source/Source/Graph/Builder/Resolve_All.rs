//! # Policy::Source::Graph::Builder::Resolve_All: Resolve_All
//!
//! ## Contract
//!
//! - Leaf `Builder::Resolve_All` of `Policy::Source::Graph`; the parent router contract applies.

impl Struct {
	pub(in crate::Source::Graph) fn Resolve_All(&mut self) {
		let Nodes:Vec<String> = self.All_Functions.keys().cloned().collect();

		for Node in Nodes {
			let Some(Function) = self.All_Functions.get(&Node).cloned() else {
				continue;
			};

			let Some(Module_Path) = self.Node_Module.get(&Node).cloned() else {
				continue;
			};

			let Class_Name = self.Node_Class.get(&Node).cloned().flatten();

			for Call in &Function.Calls {
				let Resolved = Resolve_Call(
					&Module_Path,
					Class_Name.as_deref(),
					&Function,
					Call,
					&self.Modules,
					&self.Protocol,
					&self.Graph.Command_Handlers,
					&self.Namespaces,
				);

				for (Callee, ReturnUsed) in Resolved.Edges {
					self.Add_Edge(&Node, &Callee, ReturnUsed, "Static");
				}

				for Fact in Resolved.Unresolved {
					self.Graph
						.Unresolved
						.entry(Node.clone())
						.or_default()
						.insert(Fact);
				}

				if let Some(Pseudo) = Resolved.Pseudo_Host {
					let Key = format!("{}.{}", Pseudo.Channel, Pseudo.Method);

					self.Graph.Host.entry(Key).or_insert(Pseudo);
				}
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
