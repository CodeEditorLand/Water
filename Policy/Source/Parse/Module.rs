//! # Policy::Parse::Module: one TypeScript module's AST facts
//!
//! ## Contract
//!
//! - `Parse(<Text>, <Relative_Path>) -> Result<Module, String>`: parses one
//!   module and collects imports, functions, classes, namespaces, interfaces,
//!   proxy bindings and variable initializer shapes.
//! - `Parse_Commands(<Text>, <Relative_Path>) ->
//!   Result<(Vec<Command_Registration>, Module), String>`: parses the module
//!   and collects `CommandsRegistry.registerCommand` registrations.
//! - `Service_Accessor_Target(<Expression>) -> Option<(String, String)>`:
//!   extracts `(<expr>.get(IService)).method`.
//! - `Callee_Target(<Expression>) -> Option<String>`: extracts a call target
//!   chain.
//! - `Proxy_Key_From_Expression(<Expression>) -> Option<String>`: reads the
//!   context key from `getProxy(MainContext.X)`.
//! - `Infer_Var_Init(<Expression>) -> Option<Var_Init>`: infers a variable
//!   initializer shape.
//! - `Argument_Expression(<Argument>) -> Option<&Expression>`: unwraps an
//!   expression argument.
//! - `Unwrap_Expression(<Expression>) -> &Expression`: unwraps parentheses,
//!   assertions and `await`.
//! - `New_Class_From_Expression(<Expression>) -> Option<String>`: reads `new
//!   Class(...)`.
//! - `Simple_Type_Name(<Type>) -> Option<String>`: reads a simple type
//!   reference.
//! - `MUST` record every call expression inside a function body with target
//!   chain, literal first argument and whether its result flows to a return.
//! - `MUST` keep nested class bodies separate from the enclosing function.
//! - Refuses unparsable source (mechanism: `Result` naming the path and
//!   diagnostics).
//!
//! ## Limits
//!
//! - Missing declarations are not errors here; `Graph` reports them as
//!   unresolved facts.
//! - Only static identifiers/string-literal property keys and
//!   `CommandsRegistry` registrations in two-argument or object form are
//!   recognized.
//! - Type and call extraction covers the AST shapes matched in this file, not
//!   arbitrary computed expressions.

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use oxc_allocator::Allocator;

use oxc_ast::ast::{
	Argument,
	ArrowFunctionBody,
	ArrowFunctionExpression,
	AssignmentTarget,
	BindingPattern,
	CallExpression,
	Class as Oxc_Class,
	ClassElement,
	Expression,
	FormalParameter,
	Function as Oxc_Function,
	FunctionBody,
	FunctionType,
	ImportDeclaration,
	ImportDeclarationSpecifier,
	MethodDefinition,
	ObjectExpression,
	ObjectMethodKind,
	ObjectPropertyKind,
	Program,
	PropertyKey,
	Statement,
	TSInterfaceDeclaration,
	TSType,
	TSTypeName,
	TSTypeQuery,
	TSTypeQueryExprName,
	VariableDeclarator,
};

use oxc_ast_visit::{Visit, walk};

use oxc_parser::Parser;

use oxc_span::GetSpan;

use oxc_syntax::scope::ScopeFlags;

use Schema::Schema::Protocol::Type_Name;

/// One import binding.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Import {

	/// Module specifier as written in the source.
	pub Source:String,

	/// Imported export name (`default` or `*` for default/namespace imports).
	pub Imported:String,

	/// Whether this is a namespace (`* as X`) import.
	pub Namespace:bool,

	/// Whether the import is type-only.
	pub Type_Only:bool,
}

/// A variable initializer shape used for receiver/class resolution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Var_Init {

	/// `new Class(...)`.
	New(String),

	/// `accessor.get(IInterface)`.
	Get(String),

	/// `rpcProtocol.set(_, inner)`.
	Set(Box<Var_Init>),

	/// A call to a function/factory (`createExtHostQuickOpen(...)`).
	Call(String),

	/// `...getProxy(MainContext.X)` -> context key `X`.
	Proxy(String),

	/// Explicit type annotation name.
	Type(String),
}

impl Default for Var_Init {

	fn default() -> Self { Var_Init::Type(String::new()) }
}

/// One call expression fact inside a function body.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Call {

	/// Full target chain text, e.g. `this._proxy.$showMessage`,
	/// `proxy.$input`, `extHostQuickOpen.showQuickPick`, `executeCommand`.
	pub Target:String,

	/// Last segment of the target (`$showMessage`, `showQuickPick`, ...).
	pub Method:String,

	/// Root identifier of the target (`this`, `proxy`, `extHostQuickOpen`).
	pub Root:String,

	/// Literal string first argument, when present (`executeCommand('id')`).
	pub First_Arg_String:Option<String>,

	/// Whether the call's result flows into the enclosing function's return.
	pub ReturnUsed:bool,

	/// Service interface name when the call is a chained service accessor
	/// (`accessor.get(IQuickInputService).pick(...)`).
	pub Service_Interface:Option<String>,

	/// Source span start of the call expression.
	pub Span_Start:u32,
}

/// One parsed function/helper/method/API surface body.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Function {

	/// Function or method name.
	pub Name:String,

	/// Enclosing class or namespace, when any.
	pub Class:Option<String>,

	/// Parameter names in declaration order.
	pub Params:Vec<String>,

	/// Call facts collected in the body.
	pub Calls:Vec<Call>,

	/// Local proxy bindings in this function (`const proxy`, `this._proxy`).
	pub Proxy_Bindings:BBTreeMap<String, String>,

	/// Local variable initializer types in this function.
	pub Var_Types:BBTreeMap<String, Var_Init>,

	/// `return new X(...)` class name when present (factory return type).
	pub Returns_New:Option<String>,

	/// Whether the function is declared `async`.
	pub Async:bool,

	/// Source span start of the function.
	pub Span_Start:u32,
}

/// One parsed class.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Class {

	/// Class name.
	pub Name:String,

	/// Method name -> body facts.
	pub Methods:BBTreeMap<String, Function>,

	/// `this._proxy` / `this.#proxy` -> context key from `getProxy(...)`.
	pub Proxy_Bindings:BBTreeMap<String, String>,

	/// Field name -> type annotation name.
	pub Field_Types:BBTreeMap<String, String>,
}

/// One parsed module.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Module {

	/// Path relative to the Editor root (`src/vs/...`).
	pub Path:String,

	/// Local binding -> import facts.
	pub Imports:BBTreeMap<String, Import>,

	/// Top-level function name -> body facts.
	pub Functions:BBTreeMap<String, Function>,

	/// Class name -> class facts.
	pub Classes:BBTreeMap<String, Class>,

	/// API namespace -> method -> body facts.
	pub Namespaces:BBTreeMap<String, BBTreeMap<String, Function>>,

	/// Interface name -> extended type names.
	pub Interfaces:BBTreeMap<String, Vec<String>>,

	/// File-wide proxy bindings (`const proxy = ...getProxy(...)`).
	pub Proxy_Bindings:BBTreeMap<String, String>,

	/// File-wide variable initializer shapes (top-level/factory vars).
	pub Vars:BBTreeMap<String, Var_Init>,

	/// Local const string literals (`const ID = '...'`).
	pub Const_Strings:BBTreeMap<String, String>,
}

/// One command registration (`CommandsRegistry.registerCommand(...)`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command_Registration {

	/// Registered command id.
	pub Id:String,

	/// Module path containing the registration.
	pub Module:String,

	/// Inline body or named handler reference.
	pub Handler:Command_Handler,
}

/// The handler form of a command registration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command_Handler {

	/// Inline function/arrow body collected here.
	Inline(Function),

	/// Named function in the same module (`Module::Functions[name]`).
	Named(String),
}

/// Parses one module from source text.
///
/// # Errors
///
/// Returns an `Err` naming the path and parser diagnostics when the source
/// does not parse.
pub fn Parse(Text:&str, Relative_Path:&str) -> Result<Module, String> {

	let Allocator = Allocator::default();

	let Kind = Rest::Classify::SourceType::Fn(Relative_Path);

	let Parsed = Parser::new(&Allocator, Text, Kind).parse();

	if !Parsed.diagnostics.is_empty() {
		let Errors:Vec<String> =
			Parsed.diagnostics.iter().map(|Each| Each.to_string()).collect();

		return Err(format!(
			"{}: parse errors: {}",

			Relative_Path,

			Errors.join("; ")
		));
	}

	let mut Collector = Structure_Collector {
		Text,

		Module:Module { Path:Relative_Path.to_string(), ..Module::default() },

		Class_Stack:Vec::new(),
	};

	Collector.visit_program(&Parsed.program);

	Ok(Collector.Module)
}

/// Parses command registrations from one module's source text.
///
/// # Errors
///
/// Returns an `Err` naming the path and parser diagnostics when the source
/// does not parse.
pub fn Parse_Commands(
	Text:&str,

	Relative_Path:&str,
) -> Result<(Vec<Command_Registration>, Module), String> {

	let Allocator = Allocator::default();

	let Kind = Rest::Classify::SourceType::Fn(Relative_Path);

	let Parsed = Parser::new(&Allocator, Text, Kind).parse();

	if !Parsed.diagnostics.is_empty() {
		let Errors:Vec<String> =
			Parsed.diagnostics.iter().map(|Each| Each.to_string()).collect();

		return Err(format!(
			"{}: parse errors: {}",

			Relative_Path,

			Errors.join("; ")
		));
	}

	let Module = Parse_Module_Program(&Parsed.program, Text, Relative_Path);

	let mut Collector = Command_Collector {
		Text,

		Path:Relative_Path.to_string(),

		Const_Strings:Module.Const_Strings.clone(),

		Registrations:Vec::new(),
	};

	Collector.visit_program(&Parsed.program);

	Ok((Collector.Registrations, Module))
}

/// Parses a protocol module once, collecting both its structure facts and its
/// protocol channel model from the same AST.
///
/// # Errors
///
/// Returns an `Err` naming the path and parser diagnostics when the source
/// does not parse, or the protocol refusal when `MainContext` entries or a
/// channel shape interface is missing.
pub fn Parse_Protocol(
	Text:&str,

	Relative_Path:&str,
) -> Result<(Module, Schema::Schema::Protocol::Protocol), String> {

	let Allocator = Allocator::default();

	let Kind = Rest::Classify::SourceType::Fn(Relative_Path);

	let Parsed = Parser::new(&Allocator, Text, Kind).parse();

	if !Parsed.diagnostics.is_empty() {
		let Errors:Vec<String> =
			Parsed.diagnostics.iter().map(|Each| Each.to_string()).collect();

		return Err(format!(
			"{}: parse errors: {}",

			Relative_Path,

			Errors.join("; ")
		));
	}

	let Module = Parse_Module_Program(&Parsed.program, Text, Relative_Path);

	let Protocol = Schema::Schema::Protocol::Parse_Program(
		&Parsed.program,

		Text,

		std::path::Path::new(Relative_Path),
	)?;

	Ok((Module, Protocol))
}

/// Collects module structure facts from an already parsed program.
fn Parse_Module_Program<'a>(
	Program:&Program<'a>,

	Text:&'a str,

	Relative_Path:&str,
) -> Module {

	let mut Collector = Structure_Collector {
		Text,

		Module:Module { Path:Relative_Path.to_string(), ..Module::default() },

		Class_Stack:Vec::new(),
	};

	Collector.visit_program(Program);

	Collector.Module
}

/// Collects module structure (imports, declarations, classes, namespaces).
struct Structure_Collector<'a> {

	Text:&'a str,

	Module:Module,

	Class_Stack:Vec<String>,
}

impl<'a> Visit<'a> for Structure_Collector<'a> {

	/// Records named, default and namespace imports with their type-only flag.
	fn visit_import_declaration(&mut self, It:&ImportDeclaration<'a>) {
		let Source = It.source.value.as_str().map(|Each| Each.to_string());

		if let Some(Source) = Source {
			let Type_Only = matches!(
				It.import_kind,

				oxc_ast::ast::ImportOrExportKind::Type
			);

			if let Some(Specifiers) = &It.specifiers {
				for Specifier in Specifiers {
					match Specifier {
						ImportDeclarationSpecifier::ImportSpecifier(Spec) => {
							let Imported = Module_Export_Name(&Spec.imported);

							let Local = Spec.local.name.to_string();

							let Spec_Type_Only = Type_Only
								|| matches!(
									Spec.import_kind,

									oxc_ast::ast::ImportOrExportKind::Type
								);

							self.Module.Imports.insert(
								Local,

								Import {
									Source: Source.clone(),

									Imported,

									Namespace: false,

									Type_Only: Spec_Type_Only,
								},
							);
						},

						ImportDeclarationSpecifier::ImportDefaultSpecifier(Spec) => {
							let Local = Spec.local.name.to_string();

							self.Module.Imports.insert(
								Local,

								Import {
									Source: Source.clone(),

									Imported: "default".to_string(),

									Namespace: false,

									Type_Only,
								},
							);
						},

						ImportDeclarationSpecifier::ImportNamespaceSpecifier(Spec) => {
							let Local = Spec.local.name.to_string();

							self.Module.Imports.insert(
								Local,

								Import {
									Source: Source.clone(),

									Imported: "*".to_string(),

									Namespace: true,

									Type_Only,
								},
							);
						},
					}
				}
			}
		}

		walk::walk_import_declaration(self, It);
	}

	/// Records an interface's extended type names.
	fn visit_ts_interface_declaration(
		&mut self,

		It:&TSInterfaceDeclaration<'a>,
	) {
		let Name = It.id.name.to_string();

		let mut Extends = Vec::new();

		for Heritage in &It.extends {
			if let Some(Name) = Type_Name(&Heritage.type_name) {
				Extends.push(Name);
			}
		}

		self.Module.Interfaces.insert(Name, Extends);

		walk::walk_ts_interface_declaration(self, It);
	}

	/// Records top-level function declarations and walks nested functions.
	fn visit_function(&mut self, It:&Oxc_Function<'a>, Flags:ScopeFlags) {
		if It.r#type == FunctionType::FunctionDeclaration {
			if let Some(Id) = &It.id {
				if let Some(Body) = &It.body {
					let Name = Id.name.to_string();

					let Function = Collect_Function_Body(
						&Name,

						None,

						&It.params.items,

						Some(Body),

						None,

						It.r#async,

						It.span.start,

						self.Text,
					);

					self.Module.Functions.insert(Name, Function);
				}
			}
		}

		walk::walk_function(self, It, Flags);
	}

	/// Pushes a named class and records it before walking its body.
	fn visit_class(&mut self, It:&Oxc_Class<'a>) {
		let Name =
			It.id.as_ref().map(|Id| Id.name.to_string()).unwrap_or_default();

		if Name.is_empty() {
			walk::walk_class(self, It);

			return;
		}

		self.Module.Classes.entry(Name.clone()).or_default().Name =
			Name.clone();

		self.Class_Stack.push(Name);

		walk::walk_class(self, It);

		self.Class_Stack.pop();
	}

	/// Records class methods and folds constructor proxy/field facts into the
	/// class.
	fn visit_method_definition(&mut self, It:&MethodDefinition<'a>) {
		let Some(Class_Name) = self.Class_Stack.last().cloned() else {
			walk::walk_method_definition(self, It);

			return;
		};

		let Some(Method_Name) = crate::Key_Name::Fn(&It.key) else {
			walk::walk_method_definition(self, It);

			return;
		};

		let Some(Body) = &It.value.body else {
			walk::walk_method_definition(self, It);

			return;
		};

		let Function = Collect_Function_Body(
			&Method_Name,

			Some(Class_Name.clone()),

			&It.value.params.items,

			Some(Body),

			None,

			It.value.r#async,

			It.value.span.start,

			self.Text,
		);

		if Method_Name == "constructor" {
			let Entry =
				self.Module.Classes.entry(Class_Name.clone()).or_default();

			Entry.Name = Class_Name.clone();

			for (Key, Value) in &Function.Proxy_Bindings {
				Entry.Proxy_Bindings.insert(Key.clone(), Value.clone());
			}

			for (Key, Value) in &Function.Var_Types {
				if !Entry.Field_Types.contains_key(Key) {
					if let Var_Init::Type(Type) = Value {
						Entry.Field_Types.insert(Key.clone(), Type.clone());
					}
				}
			}
		} else {
			let Entry =
				self.Module.Classes.entry(Class_Name.clone()).or_default();

			Entry.Name = Class_Name;

			Entry.Methods.insert(Method_Name, Function);
		}

		walk::walk_method_definition(self, It);
	}

	/// Records a class field's simple type annotation.
	fn visit_property_definition(
		&mut self,

		It:&oxc_ast::ast::PropertyDefinition<'a>,
	) {
		if let Some(Class_Name) = self.Class_Stack.last().cloned() {
			if let Some(Field_Name) = crate::Key_Name::Fn(&It.key) {
				if let Some(Annotation) = &It.type_annotation {
					if let Some(Type) =
						Simple_Type_Name(&Annotation.type_annotation)

					{
						let Entry = self
							.Module
							.Classes
							.entry(Class_Name.clone())
							.or_default();

						Entry.Name = Class_Name;

						Entry.Field_Types.insert(Field_Name, Type);
					}
				}
			}
		}

		walk::walk_property_definition(self, It);
	}

	/// Records namespace objects, const strings, proxy bindings and variable
	/// initializer shapes.
	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		let BindingPattern::BindingIdentifier(Id) = &It.id else {
			walk::walk_variable_declarator(self, It);

			return;
		};

		let Name = Id.name.to_string();

		let Type_Query = It.type_annotation.as_deref().and_then(|Annotation| {
			if let TSType::TSTypeQuery(Query) = &Annotation.type_annotation {
				Type_Query_Name(Query)
			} else {
				None
			}
		});

		if let Some(Namespace) = Type_Query {
			if let Some(Expression::ObjectExpression(Object)) = &It.init {
				let Methods = Collect_Namespace_Object(Object, self.Text);

				self.Module.Namespaces.insert(Namespace, Methods);
			}
		}

		if let Some(Init) = &It.init {
			if let Expression::StringLiteral(Literal) = Init {
				if let Some(Value) = Literal.value.as_str() {
					self.Module
						.Const_Strings
						.insert(Name.clone(), Value.to_string());
				}
			}

			if let Some(Key) = Proxy_Key_From_Expression(Init) {
				self.Module.Proxy_Bindings.insert(Name.clone(), Key);
			}

			let Inferred = Infer_Var_Init(Init);

			if let Some(Inferred) = Inferred {
				self.Module.Vars.insert(Name.clone(), Inferred);
			} else if let Some(Annotation) = &It.type_annotation {
				if let Some(Type) =
					Simple_Type_Name(&Annotation.type_annotation)

				{
					self.Module.Vars.insert(Name.clone(), Var_Init::Type(Type));
				}
			}
		} else if let Some(Annotation) = &It.type_annotation {
			if let Some(Type) = Simple_Type_Name(&Annotation.type_annotation) {
				self.Module.Vars.insert(Name.clone(), Var_Init::Type(Type));
			}
		}

		walk::walk_variable_declarator(self, It);
	}
}

/// Collects every method/getter in an API namespace object literal.
fn Collect_Namespace_Object(
	Object:&ObjectExpression<'_>,

	Text:&str,
) -> BBTreeMap<String, Function> {

	let mut Methods = BBTreeMap::new();

	for Property in &Object.properties {
		match Property {
			ObjectPropertyKind::ObjectProperty(Property) => {
				let Some(Name) = crate::Key_Name::Fn(&Property.key) else {
					continue;
				};

				match &Property.value {
					Expression::ArrowFunctionExpression(Arrow) => {
						let Function =
							Collect_Arrow_Function(&Name, None, Arrow, Text);

						Methods.insert(Name, Function);
					},

					Expression::FunctionExpression(Function) => {
						let Body = Function.body.as_deref();

						let Function = Collect_Function_Body(
							&Name,

							None,

							&Function.params.items,

							Body,

							None,

							Function.r#async,

							Function.span.start,

							Text,
						);

						Methods.insert(Name, Function);
					},

					Expression::ParenthesizedExpression(Paren) => {
						let Function = Collect_Expression_Function(
							&Name,

							&Paren.expression,

							Text,
						);

						Methods.insert(Name, Function);
					},

					Other => {
						let Function =
							Collect_Expression_Function(&Name, Other, Text);

						Methods.insert(Name, Function);
					},
				}
			},

			ObjectPropertyKind::MethodProperty(Method) => {
				if Method.kind == ObjectMethodKind::Set {
					continue;
				}

				let Some(Name) = crate::Key_Name::Fn(&Method.key) else {
					continue;
				};

				let Function = Collect_Function_Body(
					&Name,

					None,

					&Method.value.params.items,

					Method.value.body.as_deref(),

					None,

					Method.value.r#async,

					Method.value.span.start,

					Text,
				);

				Methods.insert(Name, Function);
			},

			ObjectPropertyKind::SpreadProperty(_) => {},
		}
	}

	Methods
}

/// Collects one function declaration/method/expression body.
fn Collect_Function_Body<'a>(
	Name:&str,

	Class:Option<String>,

	Params:&[FormalParameter<'a>],

	Body:Option<&FunctionBody<'a>>,

	Concise:Option<&Expression<'a>>,

	Async:bool,

	Span_Start:u32,

	Text:&'a str,
) -> Function {

	let mut Collector = Function_Collector {
		Text,

		Calls:Vec::new(),

		Var_Inits:BBTreeMap::new(),

		Assignments:Vec::new(),

		Returns:Vec::new(),

		Proxy_Bindings:BBTreeMap::new(),

		Vars:BBTreeMap::new(),

		Returns_New:None,
	};

	if let Some(Body) = Body {
		Collector.visit_function_body(Body);
	}

	if let Some(Expression) = Concise {
		let Facts = Facts_Of_Expression(Expression);

		Collector.Returns.push(Facts);

		if let Some(Name) = New_Class_From_Expression(Expression) {
			Collector.Returns_New = Some(Name);
		}

		Collector.visit_expression(Expression);
	}

	let Used_Calls = Compute_Return_Used(&Collector);

	for Call in &mut Collector.Calls {
		Call.ReturnUsed = Used_Calls.contains(&Call.Span_Start);
	}

	Function {
		Name:Name.to_string(),

		Class,

		Params:Params.iter().map(Param_Name).collect(),

		Calls:Collector.Calls,

		Proxy_Bindings:Collector.Proxy_Bindings,

		Var_Types:Collector.Vars,

		Returns_New:Collector.Returns_New,

		Async,

		Span_Start,
	}
}

/// Collects an arrow function body.
fn Collect_Arrow_Function<'a>(
	Name:&str,

	Class:Option<String>,

	Arrow:&ArrowFunctionExpression<'a>,

	Text:&'a str,
) -> Function {

	match &Arrow.body {
		ArrowFunctionBody::FunctionBody(Body) => {
			Collect_Function_Body(
				Name,

				Class,

				&Arrow.params.items,

				Some(Body),

				None,

				Arrow.r#async,

				Arrow.span.start,

				Text,
			)
		},

		Other => {
			let Some(Expression) = Other.as_expression() else {
				return Collect_Function_Body(
					Name,

					Class,

					&Arrow.params.items,

					None,

					None,

					Arrow.r#async,

					Arrow.span.start,

					Text,
				);
			};

			Collect_Function_Body(
				Name,

				Class,

				&Arrow.params.items,

				None,

				Some(Expression),

				Arrow.r#async,

				Arrow.span.start,

				Text,
			)
		},
	}
}

/// Collects a property-value expression as a returned expression function.
fn Collect_Expression_Function<'a>(
	Name:&str,

	Expression:&Expression<'a>,

	Text:&'a str,
) -> Function {

	let mut Collector = Function_Collector {
		Text,

		Calls:Vec::new(),

		Var_Inits:BBTreeMap::new(),

		Assignments:Vec::new(),

		Returns:Vec::new(),

		Proxy_Bindings:BBTreeMap::new(),

		Vars:BBTreeMap::new(),

		Returns_New:None,
	};

	Collector.visit_expression(Expression);

	for Call in &mut Collector.Calls {
		Call.ReturnUsed = true;
	}

	Function {
		Name:Name.to_string(),

		Class:None,

		Params:Vec::new(),

		Calls:Collector.Calls,

		Proxy_Bindings:Collector.Proxy_Bindings,

		Var_Types:Collector.Vars,

		Returns_New:New_Class_From_Expression(Expression),

		Async:false,

		Span_Start:Expression.span().start,
	}
}

/// Per-function call/taint/proxy collector.
struct Function_Collector<'a> {

	Text:&'a str,

	Calls:Vec<Call>,

	Var_Inits:BBTreeMap<String, Facts>,

	Assignments:Vec<(String, Facts)>,

	Returns:Vec<Facts>,

	Proxy_Bindings:BBTreeMap<String, String>,

	Vars:BBTreeMap<String, Var_Init>,

	Returns_New:Option<String>,
}

/// Facts about an expression used for return-dependence taint.
#[derive(Debug, Clone, Default)]
struct Facts {

	Call_Spans:BBTreeSet<u32>,

	Refs:BBTreeSet<String>,
}

impl<'a> Visit<'a> for Function_Collector<'a> {

	/// Records a direct or service-accessor call fact and walks its arguments.
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		let Direct = Callee_Target(&It.callee);

		let Chained = if Direct.is_none() {
			Service_Accessor_Target(&It.callee)
		} else {
			None
		};

		if let Some(Target) = Direct {
			let Method = Target.rsplit('.').next().unwrap_or("").to_string();

			let Root = Target.split('.').next().unwrap_or("").to_string();

			let First_Arg_String = It.arguments.first().and_then(|Argument| {
				if let Argument::StringLiteral(Literal) = Argument {
					Literal.value.as_str().map(|Each| Each.to_string())
				} else {
					None
				}
			});

			self.Calls.push(Call {
				Target,

				Method,

				Root,

				First_Arg_String,

				ReturnUsed:false,

				Service_Interface:None,

				Span_Start:It.span.start,
			});
		} else if let Some((Interface, Method)) = Chained {
			self.Calls.push(Call {
				Target:format!("{}.{}", Interface, Method),

				Method:Method.clone(),

				Root:Interface.clone(),

				First_Arg_String:None,

				ReturnUsed:false,

				Service_Interface:Some(Interface),

				Span_Start:It.span.start,
			});
		}

		walk::walk_call_expression(self, It);
	}

	/// Records local variable facts, proxy bindings and initializer shapes.
	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		if let BindingPattern::BindingIdentifier(Id) = &It.id {
			let Name = Id.name.to_string();

			if let Some(Init) = &It.init {
				let Facts = Facts_Of_Expression(Init);

				self.Var_Inits.insert(Name.clone(), Facts);

				if let Some(Key) = Proxy_Key_From_Expression(Init) {
					self.Proxy_Bindings.insert(Name.clone(), Key);
				}

				if let Some(Inferred) = Infer_Var_Init(Init) {
					self.Vars.insert(Name.clone(), Inferred);
				} else if let Some(Annotation) = &It.type_annotation {
					if let Some(Type) =
						Simple_Type_Name(&Annotation.type_annotation)

					{
						self.Vars.insert(Name, Var_Init::Type(Type));
					}
				}
			} else if let Some(Annotation) = &It.type_annotation {
				if let Some(Type) =
					Simple_Type_Name(&Annotation.type_annotation)

				{
					self.Vars.insert(Name, Var_Init::Type(Type));
				}
			}
		}

		walk::walk_variable_declarator(self, It);
	}

	/// Records proxy assignments, `this.` initializer types and reassignment
	/// facts.
	fn visit_assignment_expression(
		&mut self,

		It:&oxc_ast::ast::AssignmentExpression<'a>,
	) {
		let Facts = Facts_Of_Expression(&It.right);

		if let Some(Name) = Assignment_Target_Chain(&It.left) {
			if let Some(Key) = Proxy_Key_From_Expression(&It.right) {
				self.Proxy_Bindings.insert(Name.clone(), Key);
			}

			if Name.starts_with("this.") {
				if let Some(Inferred) = Infer_Var_Init(&It.right) {
					self.Vars.insert(Name, Inferred);
				}
			} else {
				self.Assignments.push((Name, Facts));
			}
		}

		walk::walk_assignment_expression(self, It);
	}

	/// Records returned expression facts and factory `return new` classes.
	fn visit_return_statement(
		&mut self,

		It:&oxc_ast::ast::ReturnStatement<'a>,
	) {
		if let Some(Argument) = &It.argument {
			self.Returns.push(Facts_Of_Expression(Argument));

			if let Some(Name) = New_Class_From_Expression(Argument) {
				self.Returns_New = Some(Name);
			}
		}

		walk::walk_return_statement(self, It);
	}

	/// Skips nested class bodies so their calls stay separate.
	fn visit_class(&mut self, _It:&Oxc_Class<'a>) {}
}

/// Computes the set of call span starts whose results flow into a return.
fn Compute_Return_Used(Collector:&Function_Collector<'_>) -> BBTreeSet<u32> {

	let mut Used_Calls:BBTreeSet<u32> = BBTreeSet::new();

	let mut Used_Vars:BBTreeSet<String> = BBTreeSet::new();

	for Facts in &Collector.Returns {
		Used_Calls.extend(Facts.Call_Spans.iter().copied());

		Used_Vars.extend(Facts.Refs.iter().cloned());
	}

	loop {
		let mut Changed = false;

		for (Name, Facts) in &Collector.Var_Inits {
			if Used_Vars.contains(Name) {
				for Span in &Facts.Call_Spans {
					if Used_Calls.insert(*Span) {
						Changed = true;
					}
				}

				for Ref in &Facts.Refs {
					if Used_Vars.insert(Ref.clone()) {
						Changed = true;
					}
				}
			}
		}

		for (Name, Facts) in &Collector.Assignments {
			if Used_Vars.contains(Name) {
				for Span in &Facts.Call_Spans {
					if Used_Calls.insert(*Span) {
						Changed = true;
					}
				}

				for Ref in &Facts.Refs {
					if Used_Vars.insert(Ref.clone()) {
						Changed = true;
					}
				}
			}
		}

		if !Changed {
			break;
		}
	}

	Used_Calls
}

/// Collects calls and identifier references in one expression.
fn Facts_Of_Expression(Expression:&Expression<'_>) -> Facts {

	let mut Collector = Facts_Collector::default();

	Collector.visit_expression(Expression);

	Facts { Call_Spans:Collector.Call_Spans, Refs:Collector.Refs }
}

/// Facts gathered from one expression.
#[derive(Default)]
struct Facts_Collector {

	Call_Spans:BBTreeSet<u32>,

	Refs:BBTreeSet<String>,
}

impl<'a> Visit<'a> for Facts_Collector {

	/// Records a call span start.
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		self.Call_Spans.insert(It.span.start);

		walk::walk_call_expression(self, It);
	}

	/// Records a referenced identifier name.
	fn visit_identifier_reference(
		&mut self,

		It:&oxc_ast::ast::IdentifierReference<'a>,
	) {
		self.Refs.insert(It.name.to_string());

		walk::walk_identifier_reference(self, It);
	}
}

/// Extracts the service interface from a `...get(IService)` call expression.
fn Service_Accessor_Interface(Object:&Expression<'_>) -> Option<String> {

	let Object = Unwrap_Expression(Object);

	let Expression::CallExpression(Call) = Object else {
		return None;
	};

	let Target = Callee_Target(&Call.callee)?;

	if Target != "get" && !Target.ends_with(".get") {
		return None;
	}

	let First = Call.arguments.first()?;

	let Argument = Argument_Expression(First)?;

	let Interface = match Unwrap_Expression(Argument) {
		Expression::Identifier(Id) => Id.name.to_string(),

		Other => {
			Callee_Target(Other)?.rsplit('.').next().unwrap_or("").to_string()
		},
	};

	if Interface.is_empty() { None } else { Some(Interface) }
}

/// Extracts `(<expr>.get(IService)).method` as `(IService, method)`.
pub fn Service_Accessor_Target(
	Expression:&Expression<'_>,
) -> Option<(String, String)> {

	let Expression = Unwrap_Expression(Expression);

	match Expression {
		Expression::StaticMemberExpression(Member) => {
			let Interface = Service_Accessor_Interface(&Member.object)?;

			Some((Interface, Member.property.name.to_string()))
		},

		Expression::ComputedMemberExpression(Member) => {
			let Expression::StringLiteral(Literal) =
				Unwrap_Expression(&Member.expression)

			else {
				return None;
			};

			let Method = Literal.value.as_str()?.to_string();

			let Interface = Service_Accessor_Interface(&Member.object)?;

			Some((Interface, Method))
		},

		_ => None,
	}
}

/// Extracts a call target chain from a callee expression.
pub fn Callee_Target(Expression:&Expression<'_>) -> Option<String> {

	match Expression {
		Expression::Identifier(Id) => Some(Id.name.to_string()),

		Expression::ThisExpression(_) => Some("this".to_string()),

		Expression::StaticMemberExpression(Member) => {
			let Object = Callee_Target(&Member.object)?;

			Some(format!("{}.{}", Object, Member.property.name))
		},

		Expression::PrivateFieldExpression(Member) => {
			let Object = Callee_Target(&Member.object)?;

			Some(format!("{}.#{}", Object, Member.field.name))
		},

		Expression::ComputedMemberExpression(Member) => {
			let Object = Callee_Target(&Member.object)?;

			if let Expression::StringLiteral(Literal) = &Member.expression {
				let Name = Literal.value.as_str()?;

				Some(format!("{}.{}", Object, Name))
			} else {
				None
			}
		},

		Expression::ParenthesizedExpression(Paren) => {
			Callee_Target(&Paren.expression)
		},

		Expression::TSNonNullExpression(Non_Null) => {
			Callee_Target(&Non_Null.expression)
		},

		Expression::TSAsExpression(As) => Callee_Target(&As.expression),

		Expression::TSSatisfiesExpression(Satisfies) => {
			Callee_Target(&Satisfies.expression)
		},

		Expression::TSTypeAssertion(Assertion) => {
			Callee_Target(&Assertion.expression)
		},

		_ => None,
	}
}

/// Extracts an assignment target chain.
fn Assignment_Target_Chain(Target:&AssignmentTarget<'_>) -> Option<String> {

	match Target {
		AssignmentTarget::AssignmentTargetIdentifier(Id) => {
			Some(Id.name.to_string())
		},

		AssignmentTarget::StaticMemberExpression(Member) => {
			let Object = Callee_Target(&Member.object)?;

			Some(format!("{}.{}", Object, Member.property.name))
		},

		AssignmentTarget::PrivateFieldExpression(Member) => {
			let Object = Callee_Target(&Member.object)?;

			Some(format!("{}.#{}", Object, Member.field.name))
		},

		_ => None,
	}
}

/// Reads `getProxy(MainContext.X)` from an expression.
pub fn Proxy_Key_From_Expression(Expression:&Expression<'_>) -> Option<String> {

	let Expression::CallExpression(Call) = Unwrap_Expression(Expression) else {
		return None;
	};

	let Target = Callee_Target(&Call.callee)?;

	if !Target.ends_with("getProxy") {
		return None;
	}

	let First = Call.arguments.first()?;

	let Argument = Argument_Expression(First)?;

	let Chain = Callee_Target(Argument)?;

	Some(Chain.rsplit('.').next().unwrap_or("").to_string())
}

/// Infers a variable initializer shape from the AST.
pub fn Infer_Var_Init(Expression:&Expression<'_>) -> Option<Var_Init> {

	let Expression = Unwrap_Expression(Expression);

	match Expression {
		Expression::NewExpression(New) => {
			let Class = Callee_Target(&New.callee)?;

			Some(Var_Init::New(Class))
		},

		Expression::CallExpression(Call) => {
			let Target = Callee_Target(&Call.callee)?;

			if Target.ends_with(".getProxy") || Target == "getProxy" {
				if let Some(Key) = Proxy_Key_From_Expression(Expression) {
					return Some(Var_Init::Proxy(Key));
				}
			}

			if Target.ends_with(".get") {
				if let Some(First) = Call.arguments.first() {
					if let Some(Argument) = Argument_Expression(First) {
						if let Expression::Identifier(Id) =
							Unwrap_Expression(Argument)

						{
							return Some(Var_Init::Get(Id.name.to_string()));
						}

						if let Some(Chain) = Callee_Target(Argument) {
							let Last = Chain
								.rsplit('.')
								.next()
								.unwrap_or("")
								.to_string();

							return Some(Var_Init::Get(Last));
						}
					}
				}
			}

			if Target.ends_with(".set") {
				if let Some(Second) = Call.arguments.get(1) {
					if let Some(Argument) = Argument_Expression(Second) {
						if let Some(Inner) = Infer_Var_Init(Argument) {
							return Some(Var_Init::Set(Box::new(Inner)));
						}
					}
				}
			}

			Some(Var_Init::Call(Target))
		},

		_ => None,
	}
}

/// Returns the expression inside an `Argument`, when it is one.
pub fn Argument_Expression<'a>(
	Argument:&'a Argument<'a>,
) -> Option<&'a Expression<'a>> {

	Argument.as_expression()
}

/// Unwraps parentheses/assertions/await around an expression.
pub fn Unwrap_Expression<'a>(
	mut Expression:&'a Expression<'a>,
) -> &'a Expression<'a> {

	loop {
		match Expression {
			Expression::ParenthesizedExpression(Paren) => {
				Expression = &Paren.expression;
			},

			Expression::TSNonNullExpression(Non_Null) => {
				Expression = &Non_Null.expression;
			},

			Expression::TSAsExpression(As) => {
				Expression = &As.expression;
			},

			Expression::TSSatisfiesExpression(Satisfies) => {
				Expression = &Satisfies.expression;
			},

			Expression::TSTypeAssertion(Assertion) => {
				Expression = &Assertion.expression;
			},

			Expression::AwaitExpression(Await) => {
				Expression = &Await.argument;
			},

			_ => return Expression,
		}
	}
}

/// Reads `return new Class(...)` class name.
pub fn New_Class_From_Expression(Expression:&Expression<'_>) -> Option<String> {

	let Expression = Unwrap_Expression(Expression);

	if let Expression::NewExpression(New) = Expression {
		Callee_Target(&New.callee)
	} else {
		None
	}
}

/// Reads a simple type reference name from a type annotation.
pub fn Simple_Type_Name(Type:&TSType<'_>) -> Option<String> {

	match Type {
		TSType::TSTypeReference(Reference) => Type_Name(&Reference.type_name),

		TSType::TSUnionType(Union) => {
			for Each in &Union.types {
				if let Some(Name) = Simple_Type_Name(Each) {
					return Some(Name);
				}
			}

			None
		},

		_ => None,
	}
}

/// Reads `typeof vscode.<namespace>` from a type query.
fn Type_Query_Name(Query:&TSTypeQuery<'_>) -> Option<String> {

	let Some(TSTypeName::QualifiedName(Qualified)) =
		Query.expr_name.as_ts_type_name()

	else {
		return None;
	};

	let Right = Qualified.right.name.to_string();

	let TSTypeName::IdentifierReference(Left) = &Qualified.left else {
		return None;
	};

	if Left.name.as_str() == "vscode" { Some(Right) } else { None }
}

/// Reads an import/export name.
fn Module_Export_Name(Name:&oxc_ast::ast::ModuleExportName<'_>) -> String {

	match Name {
		oxc_ast::ast::ModuleExportName::IdentifierName(Id) => {
			Id.name.to_string()
		},

		oxc_ast::ast::ModuleExportName::IdentifierReference(Id) => {
			Id.name.to_string()
		},

		oxc_ast::ast::ModuleExportName::StringLiteral(Literal) => {
			Literal
				.value
				.as_str()
				.map(|Each| Each.to_string())
				.unwrap_or_default()
		},
	}
}

/// Reads a formal parameter's bound name.
fn Param_Name(Param:&FormalParameter<'_>) -> String {

	match &Param.pattern {
		BindingPattern::BindingIdentifier(Id) => Id.name.to_string(),

		_ => String::new(),
	}
}

/// Collects command registrations in a workbench module.
struct Command_Collector<'a> {

	Text:&'a str,

	Path:String,

	Const_Strings:BBTreeMap<String, String>,

	Registrations:Vec<Command_Registration>,
}

impl<'a> Visit<'a> for Command_Collector<'a> {

	/// Detects `CommandsRegistry.registerCommand` calls and walks children.
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Some(Target) = Callee_Target(&It.callee) {
			if Target == "CommandsRegistry.registerCommand" {
				self.Registration(It);
			}
		}

		walk::walk_call_expression(self, It);
	}
}

impl<'a> Command_Collector<'a> {

	/// Parses one `registerCommand` call in two-argument or object form.
	fn Registration(&mut self, Call:&CallExpression<'a>) {
		let Some(First) = Call.arguments.first() else {
			return;
		};

		// Two-argument form: registerCommand(id, handler)
		if Call.arguments.len() >= 2 {
			let Id = self.Command_Id(First);

			let Some(Id) = Id else {
				return;
			};

			let Some(Handler_Arg) = Call.arguments.get(1) else {
				return;
			};

			if let Some(Handler) = self.Handler(Handler_Arg, &Id) {
				self.Registrations.push(Command_Registration {
					Id,

					Module:self.Path.clone(),

					Handler,
				});
			}

			return;
		}

		// Object form: registerCommand({ id, handler })
		let Some(Argument) = Argument_Expression(First) else {
			return;
		};

		let Expression::ObjectExpression(Object) = Unwrap_Expression(Argument)

		else {
			return;
		};

		let mut Id:Option<String> = None;

		let mut Handler:Option<Command_Handler> = None;

		for Property in &Object.properties {
			let ObjectPropertyKind::ObjectProperty(Property) = Property else {
				continue;
			};

			let Some(Key) = crate::Key_Name::Fn(&Property.key) else {
				continue;
			};

			if Key == "id" {
				Id = self.Expression_Command_Id(&Property.value);
			} else if Key == "handler" {
				Handler = self.Expression_Handler(&Property.value, "");
			}
		}

		if let (Some(Id), Some(Handler)) = (Id, Handler) {
			let Handler = match Handler {
				Command_Handler::Inline(Function) => {
					let mut Function = Function;

					Function.Name = format!("Command:{}", Id);

					Command_Handler::Inline(Function)
				},

				Command_Handler::Named(Name) => Command_Handler::Named(Name),
			};

			self.Registrations.push(Command_Registration {
				Id,

				Module:self.Path.clone(),

				Handler,
			});
		}
	}

	/// Reads a literal or const-string command id argument.
	fn Command_Id(&self, Argument:&Argument<'a>) -> Option<String> {
		if let Argument::StringLiteral(Literal) = Argument {
			return Literal.value.as_str().map(|Each| Each.to_string());
		}

		if let Some(Expression) = Argument_Expression(Argument) {
			return self.Expression_Command_Id(Expression);
		}

		None
	}

	/// Reads a string literal or known const-string identifier as a command id.
	fn Expression_Command_Id(
		&self,

		Expression:&Expression<'a>,
	) -> Option<String> {
		let Expression = Unwrap_Expression(Expression);

		match Expression {
			Expression::StringLiteral(Literal) => {
				Literal.value.as_str().map(|Each| Each.to_string())
			},

			Expression::Identifier(Id) => {
				self.Const_Strings.get(Id.name.as_str()).cloned()
			},

			_ => None,
		}
	}

	/// Reads a handler argument expression.
	fn Handler(
		&self,

		Argument:&Argument<'a>,

		Id:&str,
	) -> Option<Command_Handler> {
		if let Some(Expression) = Argument_Expression(Argument) {
			return self.Expression_Handler(Expression, Id);
		}

		None
	}

	/// Reads an inline arrow/function expression or a named handler identifier.
	fn Expression_Handler(
		&self,

		Expression:&Expression<'a>,

		Id:&str,
	) -> Option<Command_Handler> {
		let Expression = Unwrap_Expression(Expression);

		match Expression {
			Expression::ArrowFunctionExpression(Arrow) => {
				let Function = Collect_Arrow_Function(
					&format!("Command:{}", Id),

					None,

					Arrow,

					self.Text,
				);

				Some(Command_Handler::Inline(Function))
			},

			Expression::FunctionExpression(Function) => {
				let Collected = Collect_Function_Body(
					&format!("Command:{}", Id),

					None,

					&Function.params.items,

					Function.body.as_deref(),

					None,

					Function.r#async,

					Function.span.start,

					self.Text,
				);

				Some(Command_Handler::Inline(Collected))
			},

			Expression::Identifier(Id_Ref) => {
				Some(Command_Handler::Named(Id_Ref.name.to_string()))
			},

			_ => None,
		}
	}
}
