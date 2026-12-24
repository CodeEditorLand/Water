//! # Policy::Source::Graph::Builder::Index_Modules: Index_Modules
//!
//! ## Contract
//!
//! - Leaf `Builder::Index_Modules` of `Policy::Source::Graph`; the parent router contract applies.

impl Struct {
	pub(in crate::Source::Graph) fn Index_Modules(&mut self) {
		let Paths:Vec<String> = self.Modules.keys().cloned().collect();

		for Path in Paths {
			let Module = self.Modules[&Path].clone();

			// Top-level/helper functions.
			for (Name, Function) in &Module.Functions {
				let ID = format!("{}#{}", Path, Name);

				self.All_Functions.insert(ID.clone(), Function.clone());

				self.Node_Module.insert(ID.clone(), Path.clone());

				self.Node_Class.insert(ID.clone(), None);

				self.Graph.Symbols.insert(
					ID.clone(),
					Symbol {
						ID,
						Module:Path.clone(),
						Name:Name.clone(),
						Class:None,
					},
				);
			}

			// Class methods.
			for (Class_Name, Class) in &Module.Classes {
				for (Method_Name, Function) in &Class.Methods {
					let ID = format!("{}#{}.{}", Path, Class_Name, Method_Name);

					self.All_Functions.insert(ID.clone(), Function.clone());

					self.Node_Module.insert(ID.clone(), Path.clone());

					self.Node_Class
						.insert(ID.clone(), Some(Class_Name.clone()));

					self.Graph.Symbols.insert(
						ID.clone(),
						Symbol {
							ID,
							Module:Path.clone(),
							Name:Method_Name.clone(),
							Class:Some(Class_Name.clone()),
						},
					);
				}
			}

			// API namespace surfaces.
			for (Namespace, Methods) in &Module.Namespaces {
				for (Method_Name, Function) in Methods {
					let Surface =
						format!("VSCodeAPI/{}/{}", Namespace, Method_Name);

					self.Namespaces
						.entry(Namespace.clone())
						.or_default()
						.insert(Method_Name.clone());

					let mut Function = Function.clone();

					Function.Name = Method_Name.clone();

					Function.Class = Some(Namespace.clone());

					self.All_Functions.insert(Surface.clone(), Function);

					self.Node_Module.insert(Surface.clone(), Path.clone());

					self.Node_Class
						.insert(Surface.clone(), Some(Namespace.clone()));

					self.Graph.Symbols.insert(
						Surface.clone(),
						Symbol {
							ID:Surface.clone(),
							Module:Path.clone(),
							Name:Method_Name.clone(),
							Class:Some(Namespace.clone()),
						},
					);

					self.Graph.Surfaces.push(Surface);
				}
			}
		}

		self.Graph.Surfaces.sort();

		self.Graph.Surfaces.dedup();

		// Protocol host methods and aliases.
		for (Channel_Name, Channel) in &self.Protocol.Channels {
			for (Method_Name, Signature) in &Channel.Methods {
				let mut Signature = Signature.clone();

				Signature.Channel = Channel_Name.clone();

				Signature.Method = Method_Name.clone();

				self.Graph.Host.insert(
					format!("{}.{}", Channel_Name, Method_Name),
					Signature,
				);
			}
		}

		self.Graph.Channel_Aliases = self.Protocol.Aliases.clone();

		for Shape_Name in self.Protocol.Shapes.keys() {
			self.Graph.Shapes.insert(Shape_Name.clone());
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
