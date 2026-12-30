//! # Policy::Source::Graph::Builder::Resolve_All: Resolve_All
//!
//! ## Contract
//!
//! - Leaf `Builder::Resolve_All` of `Policy::Source::Graph`; the parent router
//!   contract applies.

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
			Proxy_Key::Fn as Proxy_Key,
			Resolved::Struct as Resolved,
			Resolved_Type::Enum as Resolved_Type,
		},
	},
};

use super::Struct;
