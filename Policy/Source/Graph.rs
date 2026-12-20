//! # Policy::Graph: resolve module/import/lexical bindings into a call graph
//!
//! ## Contract
//!
//! - `Build(<Input>) -> Result<Graph, String>`: resolves parsed modules and
//!   protocol into the merged graph model.
//! - `Resolve_Import_Path(<From_Module>, <Source>) -> Option<String>`: resolves
//!   a relative TypeScript import to a module path key.
//! - `MUST` create one `VSCodeAPI/<ns>/<method>` surface root per API namespace
//!   method, record every protocol shape interface name in `Graph::Shapes`, and
//!   create symbol nodes `<module>#<name>` / `<module>#<Class>.<method>`.
//! - `MUST` resolve imports, lexical proxy bindings, variable receiver types
//!   and class field types to declaration nodes; validate host calls against
//!   `extHost.protocol.ts` shapes; and resolve literal `executeCommand('<id>')`
//!   calls through the command registration map.
//! - Refuses to guess missing declarations: unresolved channels, methods,
//!   imports and command handlers are recorded in `Graph::Unresolved` under the
//!   calling node (mechanism: `Graph::Unresolved`).
//!
//! ## Limits
//!
//! - Calls to JavaScript globals, parameters and local variables are ignored.
//! - Resolution depth for classes, functions and variable initializers is
//!   capped at 8.
//! - `Build` currently never returns `Err`; the `Result` signature is reserved.

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use Schema::Schema::Protocol::{Host_Method, Protocol};

use crate::{
	Model::{Edge, Graph, Input_Digest, Symbol},
	Parse::Module::{
		Call,
		Class,
		Command_Handler,
		Command_Registration,
		Function,
		Module,
		Var_Init,
	},
	Rules,
};

/// Inputs to `Build`.
#[derive(Debug, Clone, Default)]
pub struct Input {

	/// Parsed modules keyed by relative path.
	pub Modules:BBTreeMap<String, Module>,

	/// Parsed protocol channels and aliases.
	pub Protocol:Protocol,

	/// Command registrations found in workbench modules.
	pub Commands:Vec<Command_Registration>,

	/// Pinned source inputs with their digests.
	pub Inputs:Vec<Input_Digest>,

	/// Digest over all pinned inputs.
	pub Source_Digest:String,

	/// Parser/rules version pinned in the output.
	pub Parser:String,

	/// Editor git commit when available.
	pub Editor_Commit:Option<String>,
}

/// Resolved call edge produced by one call fact.
#[derive(Debug, Clone, Default)]
struct Resolved {

	Edges:Vec<(String, bool)>,

	Unresolved:Vec<String>,

	Pseudo_Host:Option<Host_Method>,
}

/// Builds the merged static graph.
///
/// # Errors
///
/// Never returns `Err` today; unresolved facts are stored in
/// `Graph::Unresolved`.
pub fn Build(Input:Input) -> Result<Graph, String> {

	let mut Builder = Builder {
		Modules:Input.Modules,

		Protocol:Input.Protocol,

		Commands:Input.Commands,

		All_Functions:BBTreeMap::new(),

		Node_Module:BBTreeMap::new(),

		Node_Class:BBTreeMap::new(),

		Namespaces:BBTreeMap::new(),

		Graph:Graph {
			Inputs:Input.Inputs,

			Source_Digest:Input.Source_Digest,

			Parser:Input.Parser,

			Editor_Commit:Input.Editor_Commit,

			..Graph::default()
		},
	};

	Builder.Index_Modules();

	Builder.Index_Commands();

	Builder.Resolve_All();

	Ok(Builder.Graph)
}

/// Working state for one `Build` pass.
struct Builder {

	Modules:BBTreeMap<String, Module>,

	Protocol:Protocol,

	Commands:Vec<Command_Registration>,

	All_Functions:BBTreeMap<String, Function>,

	Node_Module:BBTreeMap<String, String>,

	Node_Class:BBTreeMap<String, Option<String>>,

	Namespaces:BBTreeMap<String, BBTreeSet<String>>,

	Graph:Graph,
}

impl Builder {

	/// Indexes module functions, class methods, API surfaces, host methods and
	/// aliases.
	fn Index_Modules(&mut self) {
		let Paths:Vec<String> = self.Modules.keys().cloned().collect();

		for Path in Paths {
			let Module = self.Modules[&Path].clone();

			// Top-level/helper functions.
			for (Name, Function) in &Module.Functions {
				let Id = format!("{}#{}", Path, Name);

				self.All_Functions.insert(Id.clone(), Function.clone());

				self.Node_Module.insert(Id.clone(), Path.clone());

				self.Node_Class.insert(Id.clone(), None);

				self.Graph.Symbols.insert(
					Id.clone(),

					Symbol {
						Id,
						Module:Path.clone(),
						Name:Name.clone(),
						Class:None,
					},
				);
			}

			// Class methods.
			for (Class_Name, Class) in &Module.Classes {
				for (Method_Name, Function) in &Class.Methods {
					let Id = format!("{}#{}.{}", Path, Class_Name, Method_Name);

					self.All_Functions.insert(Id.clone(), Function.clone());

					self.Node_Module.insert(Id.clone(), Path.clone());

					self.Node_Class
						.insert(Id.clone(), Some(Class_Name.clone()));

					self.Graph.Symbols.insert(
						Id.clone(),

						Symbol {
							Id,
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
							Id:Surface.clone(),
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

	/// Indexes command nodes and links each registration to its handler.
	fn Index_Commands(&mut self) {
		let Commands = self.Commands.clone();

		for Registration in Commands {
			let Command_Node = format!("Command:{}", Registration.Id);

			self.Graph.Symbols.insert(
				Command_Node.clone(),

				Symbol {
					Id:Command_Node.clone(),
					Module:Registration.Module.clone(),
					Name:format!("Command:{}", Registration.Id),
					Class:None,
				},
			);

			self.Node_Module
				.insert(Command_Node.clone(), Registration.Module.clone());

			self.Node_Class.insert(Command_Node.clone(), None);

			let Handler_Node = match Registration.Handler {
				Command_Handler::Inline(Function) => {
					let Id = format!(
						"{}#Command:{}",

						Registration.Module, Registration.Id
					);

					let mut Function = Function;

					Function.Name = format!("Command:{}", Registration.Id);

					self.All_Functions.insert(Id.clone(), Function);

					self.Node_Module
						.insert(Id.clone(), Registration.Module.clone());

					self.Node_Class.insert(Id.clone(), None);

					self.Graph.Symbols.insert(
						Id.clone(),

						Symbol {
							Id:Id.clone(),
							Module:Registration.Module.clone(),
							Name:format!("Command:{}", Registration.Id),
							Class:None,
						},
					);

					Some(Id)
				},

				Command_Handler::Named(Name) => {
					let Id = format!("{}#{}", Registration.Module, Name);

					if self.All_Functions.contains_key(&Id) {
						Some(Id)
					} else {
						self.Graph
							.Unresolved
							.entry(Command_Node.clone())
							.or_default()
							.insert(format!(
								"Command_Handler_Missing: {} -> {}",

								Registration.Id, Name
							));

						None
					}
				},
			};

			if let Some(Handler_Node) = Handler_Node {
				self.Graph
					.Command_Handlers
					.insert(Registration.Id.clone(), Handler_Node.clone());

				self.Add_Edge(&Command_Node, &Handler_Node, true, "Static");
			}
		}
	}

	/// Resolves every function's calls into edges, unresolved facts and pseudo
	/// hosts.
	fn Resolve_All(&mut self) {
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

	/// Adds or merges one directed edge with its provenance source.
	fn Add_Edge(&mut self, From:&str, To:&str, ReturnUsed:bool, Source:&str) {
		let Edge = self
			.Graph
			.Adjacency
			.entry(From.to_string())
			.or_default()
			.entry(To.to_string())
			.or_default();

		Edge.ReturnUsed |= ReturnUsed;

		Edge.Sources.insert(Source.to_string());
	}
}

/// Resolves one call fact in the context of its function and module.
fn Resolve_Call(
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
		if let Some(Channel) = Rules::Service_Channel(Interface) {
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

			let Field_Type = Class_Name.and_then(|Class_Name| {
				Module
					.Classes
					.get(Class_Name)
					.and_then(|Class| Class.Field_Types.get(Field_Name))
					.cloned()
			});

			if let Some(Type_Name) = Field_Type {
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
				let Exists = Module
					.Classes
					.get(Class_Name)
					.is_some_and(|Class| Class.Methods.contains_key(Method));

				if Exists {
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
				if let Some(Channel) = Rules::Service_Channel(&Interface) {
					let Node = format!("Workbench/{}/{}", Channel, Method);

					Out.Edges.push((Node, Call.ReturnUsed));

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

/// Adds a host edge, validating channel + method against the protocol.
fn Resolve_Host(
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

/// Resolves a member call on a class instance.
fn Resolve_Class_Member(
	Module_Path:&str,

	Class_Name:&str,

	Method:&str,

	Modules:&BBTreeMap<String, Module>,

	ReturnUsed:bool,

	Out:&mut Resolved,
) {

	let Some(Module) = Modules.get(Module_Path) else {
		return;
	};

	let Some(Class) = Module.Classes.get(Class_Name) else {
		return;
	};

	if Class.Methods.contains_key(Method) {
		Out.Edges.push((
			format!("{}#{}.{}", Module_Path, Class_Name, Method),

			ReturnUsed,
		));
	} else {
		Out.Unresolved
			.push(format!("Method_Missing: {}.{}", Class_Name, Method));
	}
}

/// Resolves a member call on a type name (class or service interface).
fn Resolve_Type_Member(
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
	} else if let Some(Channel) = Rules::Service_Channel(Type_Name) {
		Out.Edges
			.push((format!("Workbench/{}/{}", Channel, Method), ReturnUsed));

		Out.Pseudo_Host = Some(Host_Method {
			Channel:Channel.to_string(),

			Method:Method.to_string(),

			..Host_Method::default()
		});
	}
}

/// Finds a lexical proxy context key for a receiver name/field.
fn Proxy_Key(
	Module_Path:&str,

	Class_Name:Option<&str>,

	Function:&Function,

	Module:&Module,

	Receiver:&str,
) -> Option<String> {

	if let Some(Key) = Function.Proxy_Bindings.get(Receiver) {
		return Some(Key.clone());
	}

	if let Some(Class_Name) = Class_Name {
		if let Some(Class) = Module.Classes.get(Class_Name) {
			if let Some(Key) = Class.Proxy_Bindings.get(Receiver) {
				return Some(Key.clone());
			}
		}
	}

	if let Some(Key) = Module.Proxy_Bindings.get(Receiver) {
		return Some(Key.clone());
	}

	if let Some(Var_Init::Proxy(Key)) = Function.Var_Types.get(Receiver) {
		return Some(Key.clone());
	}

	if let Some(Var_Init::Proxy(Key)) = Module.Vars.get(Receiver) {
		return Some(Key.clone());
	}

	let _ = Module_Path;

	None
}

/// Resolved receiver type.
enum Resolved_Type {

	/// A class instance in a module (`Target_Path`, `Target_Class`).
	Instance(String, String),

	/// A service interface resolved through `Rules::Service_Channel`.
	Service(String),
}

/// Resolves a variable initializer to a class instance or service interface.
fn Resolve_Var_Type(
	Module_Path:&str,

	Init:&Var_Init,

	Modules:&BBTreeMap<String, Module>,

	Depth:usize,
) -> Option<Resolved_Type> {

	if Depth > 8 {
		return None;
	}

	match Init {
		Var_Init::New(Class) | Var_Init::Type(Class) => {
			if let Some((Target_Path, Target_Class)) =
				Resolve_Class(Module_Path, Class, Modules, 0)

			{
				Some(Resolved_Type::Instance(Target_Path, Target_Class))
			} else if Init_Is_Type(Init) {
				Some(Resolved_Type::Service(Class.clone()))
			} else {
				None
			}
		},

		Var_Init::Get(Interface) => {
			if let Some((Target_Path, Target_Class)) =
				Resolve_Class(Module_Path, Interface, Modules, 0)

			{
				Some(Resolved_Type::Instance(Target_Path, Target_Class))
			} else {
				Some(Resolved_Type::Service(Interface.clone()))
			}
		},

		Var_Init::Set(Inner) => {
			Resolve_Var_Type(Module_Path, Inner, Modules, Depth + 1)
		},

		Var_Init::Call(Function_Name) => {
			if let Some((Target_Path, Target_Name)) =
				Resolve_Function(Module_Path, Function_Name, Modules, Depth + 1)

			{
				if let Some(Target) = Modules.get(&Target_Path) {
					if let Some(Function) = Target.Functions.get(&Target_Name) {
						if let Some(Class) = &Function.Returns_New {
							if let Some((Class_Path, Class_Name)) =
								Resolve_Class(&Target_Path, Class, Modules, 0)

							{
								return Some(Resolved_Type::Instance(
									Class_Path, Class_Name,
								));
							}
						}
					}
				}
			}

			None
		},

		Var_Init::Proxy(_) => None,
	}
}

/// Returns whether an initializer is an explicit type annotation.
fn Init_Is_Type(Init:&Var_Init) -> bool { matches!(Init, Var_Init::Type(_)) }

/// Resolves a class/interface name to a class declaration.
fn Resolve_Class(
	Module_Path:&str,

	Name:&str,

	Modules:&BBTreeMap<String, Module>,

	Depth:usize,
) -> Option<(String, String)> {

	if Depth > 8 {
		return None;
	}

	let Module = Modules.get(Module_Path)?;

	if Module.Classes.contains_key(Name) {
		return Some((Module_Path.to_string(), Name.to_string()));
	}

	if let Some(Extends) = Module.Interfaces.get(Name) {
		for Parent in Extends {
			if let Some(Found) =
				Resolve_Class(Module_Path, Parent, Modules, Depth + 1)

			{
				return Some(Found);
			}
		}
	}

	if let Some(Import) = Module.Imports.get(Name) {
		if !Import.Namespace {
			if let Some(Target_Path) =
				Resolve_Import_Path(Module_Path, &Import.Source)

			{
				if Modules.contains_key(&Target_Path) {
					if let Some(Found) = Resolve_Class(
						&Target_Path,

						&Import.Imported,

						Modules,

						Depth + 1,
					) {
						return Some(Found);
					}
				}
			}
		}
	}

	None
}

/// Resolves a function name to a top-level function declaration.
fn Resolve_Function(
	Module_Path:&str,

	Name:&str,

	Modules:&BBTreeMap<String, Module>,

	Depth:usize,
) -> Option<(String, String)> {

	if Depth > 8 {
		return None;
	}

	let Module = Modules.get(Module_Path)?;

	if Module.Functions.contains_key(Name) {
		return Some((Module_Path.to_string(), Name.to_string()));
	}

	if let Some(Import) = Module.Imports.get(Name) {
		if !Import.Namespace {
			if let Some(Target_Path) =
				Resolve_Import_Path(Module_Path, &Import.Source)

			{
				if let Some(Target) = Modules.get(&Target_Path) {
					if Target.Functions.contains_key(&Import.Imported) {
						return Some((Target_Path, Import.Imported.clone()));
					}
				}
			}
		}
	}

	None
}

/// Resolves a relative import to a module path key.
pub fn Resolve_Import_Path(From_Module:&str, Source:&str) -> Option<String> {

	if !Source.starts_with('.') {
		return None;
	}

	let Directory = From_Module
		.rsplit_once('/')
		.map(|(Directory, _)| Directory)
		.unwrap_or("");

	let mut Parts:Vec<&str> =
		Directory.split('/').filter(|Segment| !Segment.is_empty()).collect();

	for Segment in Source.split('/') {
		match Segment {
			"." | "" => {},

			".." => {
				Parts.pop();
			},

			Other => Parts.push(Other),
		}
	}

	let mut Path = Parts.join("/");

	if let Some(Stripped) = Path.strip_suffix(".js") {
		Path = format!("{}.ts", Stripped);
	} else if let Some(Stripped) = Path.strip_suffix(".mjs") {
		Path = format!("{}.mts", Stripped);
	} else if !Path.ends_with(".ts") && !Path.ends_with(".mts") {
		Path.push_str(".ts");
	}

	Some(Path)
}

/// Known JavaScript/TypeScript globals and runtime helpers.
fn Is_Builtin(Name:&str) -> bool {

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
