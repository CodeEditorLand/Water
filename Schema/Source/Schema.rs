//! # WaterSchema::Schema: the VS Code TypeScript schema parser
//!
//! ## What this is
//!
//! Parses three vendored VS Code TypeScript files with Rest/OXC and derives a
//! typed schema whose identifiers are copied 1:1 from the source:
//!
//! - `languageFeatures.ts`: the `ILanguageFeaturesService` interface, its
//!   `readonly <field>: LanguageFeatureRegistry<T>` fields, and its methods.
//! - `extHost.api.impl.ts`: the `languages` namespace object's exact
//!   `register*Provider` methods, including the `extHostLanguageFeatures`
//!   method each one calls (`Targets`).
//! - `vscode.d.ts`: every exported namespace function
//!   (`window.showInformationMessage`, `workspace.openTextDocument`,
//!   `commands.executeCommand`, ...) with its parameter names/types/optionality
//!   and return type text (`API`).
//!
//! `Parse::Fn` returns the typed `Model` for the two language-feature files;
//! `Parse::Fn_With_API` additionally parses `vscode.d.ts`; `Parse::API` parses
//! only the API methods. `Fn` writes `<Out>/schema.json` (deriving the
//! `vscode.d.ts` path from `extHost.api.impl.ts` when not given explicitly) and
//! returns the number of extracted language-feature fields and methods.
//!
//! ## What it refuses
//!
//! - A missing or unparsable source file: returned as `Err` naming the path.
//! - A missing `ILanguageFeaturesService` interface or `languages` object:
//!   returned as `Err`, never an empty schema.
//! - A guessed or normalized identifier: names come from AST nodes verbatim, so
//!   near-duplicates stay distinct.
//! - A text scan: no regex, line scan or token matching decides a fact.

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

use oxc_allocator::Allocator;
use oxc_ast::ast::{
	ArrowFunctionExpression,
	BindingPattern,
	CallExpression,
	Declaration,
	Expression,
	Function,
	ObjectExpression,
	ObjectPropertyKind,
	PropertyKey,
	Statement,
	TSInterfaceDeclaration,
	TSMethodSignature,
	TSModuleBlock,
	TSNamespaceDeclaration,
	TSNamespaceDeclarationBody,
	TSPropertySignature,
	TSSignature,
	TSType,
	TSTypeAnnotation,
	TSTypeName,
	VariableDeclarator,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::GetSpan;
use serde::{Deserialize, Serialize};

/// The derived VS Code language-feature schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Model {
	/// Interfaces parsed from `languageFeatures.ts`.
	pub Interfaces:Vec<Interface>,

	/// `languages.register*Provider` methods parsed from
	/// `extHost.api.impl.ts`.
	pub Methods:Vec<Method>,

	/// Exported namespace functions from `vscode.d.ts`, sorted by
	/// `(Namespace, Name)` with source order preserved within overloads.
	#[serde(default, rename = "api")]
	pub API:Vec<API>,
}

/// One exported VS Code API function from `vscode.d.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct API {
	/// Exact namespace name (`window`, `workspace`, `commands`, ...).
	pub Namespace:String,

	/// Exact function name (`showInformationMessage`, `openTextDocument`,
	/// ...).
	pub Name:String,

	/// Parameters in source order, including a trailing rest parameter.
	pub Params:Vec<API_Param>,

	/// Exact return type text from the AST (`Thenable<T | undefined>`).
	pub Returns:String,
}

/// One parameter of an exported VS Code API function.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct API_Param {
	/// Exact parameter identifier (or pattern text for a destructured
	/// parameter).
	pub Name:String,

	/// Exact type text from the AST (`string`, `MessageOptions`, `T[]`).
	pub Type:String,

	/// Whether the parameter can be omitted: `?` on a formal parameter, or a
	/// rest parameter (`...items: T[]`).
	pub Optional:bool,
}

/// Maps `"<Namespace>.<Name>"` to its parameter list for every API method.
///
/// Overloaded functions keep the first source-order overload here; every
/// overload remains in `Model.API`.
pub fn API_Params(Model:&Model) -> BTreeMap<String, Vec<API_Param>> {
	let mut Map:BTreeMap<String, Vec<API_Param>> = BTreeMap::new();

	for API in &Model.API {
		Map.entry(format!("{}.{}", API.Namespace, API.Name))
			.or_insert_with(|| API.Params.clone());
	}

	Map
}

/// One TypeScript interface from the schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Interface {
	/// Exact interface name (`ILanguageFeaturesService`).
	pub Name:String,

	/// `readonly <field>: LanguageFeatureRegistry<T>` fields, in source order.
	pub Fields:Vec<Field>,

	/// Interface methods, in source order.
	pub Methods:Vec<Method>,
}

/// One field of an interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Field {
	/// Exact field name (`hoverProvider`, `completionProvider`, ...).
	pub Name:String,

	/// Exact field type text (`LanguageFeatureRegistry<HoverProvider>`).
	pub Type:String,

	/// Whether the source field is `readonly`.
	pub Readonly:bool,
}

/// One method, either on an interface or on the `languages` namespace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Method {
	/// Exact method name (`registerCodeActionsProvider`, ...).
	pub Name:String,

	/// Namespace the method belongs to (`languages` or the interface name).
	pub Namespace:String,

	/// Signature with parameters and return type, whitespace collapsed.
	pub Signature:String,

	/// `extHostLanguageFeatures.register*Provider` calls made by this method.
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub Targets:Vec<String>,
}

/// Parses the VS Code sources into the typed schema model.
pub mod Parse {
	use super::*;

	/// Parse `LanguageFeatures` and `ExtHost` into a `Model` without API
	/// methods (`API` is empty).
	pub fn Fn(LanguageFeatures:&Path, ExtHost:&Path) -> Result<Model, String> {
		Parse_Pair(LanguageFeatures, ExtHost).map(|(Interfaces, Methods)| {
			Model { Interfaces, Methods, API:Vec::new() }
		})
	}

	/// Parse `LanguageFeatures`, `ExtHost` and `VscodeDts` into a `Model`.
	pub fn Fn_With_API(
		LanguageFeatures:&Path,

		ExtHost:&Path,

		VscodeDts:&Path,
	) -> Result<Model, String> {
		let (Interfaces, Methods) = Parse_Pair(LanguageFeatures, ExtHost)?;

		let API = API(VscodeDts)?;

		Ok(Model { Interfaces, Methods, API })
	}

	/// Parse only the exported namespace functions from `vscode.d.ts`,
	/// sorted by `(Namespace, Name)` with overloads in source order.
	pub fn API(VscodeDts:&Path) -> Result<Vec<API>, String> {
		let Text = crate::File::Read(VscodeDts)
			.map_err(|Error| format!("{}: {}", VscodeDts.display(), Error))?;

		Parse_API(&Text, VscodeDts)
	}

	/// Shared two-file parse for `languageFeatures.ts` and
	/// `extHost.api.impl.ts`.
	fn Parse_Pair(
		LanguageFeatures:&Path,

		ExtHost:&Path,
	) -> Result<(Vec<Interface>, Vec<Method>), String> {
		let FeaturesText =
			crate::File::Read(LanguageFeatures).map_err(|Error| {
				format!("{}: {}", LanguageFeatures.display(), Error)
			})?;

		let Features = Parse_Features(&FeaturesText, LanguageFeatures)?;

		let ExtHostText = crate::File::Read(ExtHost)
			.map_err(|Error| format!("{}: {}", ExtHost.display(), Error))?;

		let Methods = Parse_ExtHost(&ExtHostText, ExtHost)?;

		Ok((vec![Features], Methods))
	}
}

/// Parses the VS Code schema and writes `<Out>/schema.json`.
///
/// The `vscode.d.ts` path is derived from `ExtHost`'s standard location
/// (`<Editor>/src/vs/workbench/api/common/extHost.api.impl.ts` ->
/// `<Editor>/src/vscode-dts/vscode.d.ts`). Returns the number of extracted
/// language-feature declarations (interface fields + interface methods +
/// `languages` methods); API methods are stored in `Model.API`.
pub fn Fn(
	LanguageFeatures:&Path,

	ExtHost:&Path,

	Out:&Path,
) -> Result<usize, String> {
	let VscodeDts = Vscode_Dts(ExtHost)?;

	Fn_With_API(LanguageFeatures, ExtHost, &VscodeDts, Out)
}

/// Parses the VS Code schema with an explicit `vscode.d.ts` path and writes
/// `<Out>/schema.json`.
///
/// Returns the number of extracted language-feature declarations (interface
/// fields + interface methods + `languages` methods); API methods are stored
/// in `Model.API`.
pub fn Fn_With_API(
	LanguageFeatures:&Path,

	ExtHost:&Path,

	VscodeDts:&Path,

	Out:&Path,
) -> Result<usize, String> {
	let Model = Parse::Fn_With_API(LanguageFeatures, ExtHost, VscodeDts)?;

	crate::File::Ensure(Out)?;

	crate::JSON::Write(&Out.join("schema.json"), &Model)?;

	let Count = Model
		.Interfaces
		.iter()
		.map(|Each| Each.Fields.len() + Each.Methods.len())
		.sum::<usize>()
		+ Model.Methods.len();

	Ok(Count)
}

/// Derives the vendored `vscode.d.ts` path from an `extHost.api.impl.ts` path.
fn Vscode_Dts(ExtHost:&Path) -> Result<PathBuf, String> {
	let Source = ExtHost.ancestors().nth(5).ok_or_else(|| {
		format!("cannot derive vscode.d.ts from {}", ExtHost.display())
	})?;

	Ok(Source.join("vscode-dts").join("vscode.d.ts"))
}

/// Parse `ILanguageFeaturesService` from `languageFeatures.ts`.
fn Parse_Features(Text:&str, Path:&Path) -> Result<Interface, String> {
	let Allocator = Allocator::default();

	let Kind = Rest::Classify::SourceType::Fn(&Path.to_string_lossy());

	let Parsed = Parser::new(&Allocator, Text, Kind).parse();

	Check_Diagnostics(&Parsed.diagnostics, Path)?;

	let mut Collector = Interface_Collector { Text, Out:Vec::new() };

	Collector.visit_program(&Parsed.program);

	match Collector.Out.len() {
		1 => Ok(Collector.Out.remove(0)),

		0 => {
			Err(format!(
				"interface ILanguageFeaturesService not found in {}",
				Path.display()
			))
		},

		Count => {
			Err(format!(
				"expected one interface ILanguageFeaturesService in {}, found \
				 {}",
				Path.display(),
				Count
			))
		},
	}
}

/// Parse the `languages` namespace object from `extHost.api.impl.ts`.
fn Parse_ExtHost(Text:&str, Path:&Path) -> Result<Vec<Method>, String> {
	let Allocator = Allocator::default();

	let Kind = Rest::Classify::SourceType::Fn(&Path.to_string_lossy());

	let Parsed = Parser::new(&Allocator, Text, Kind).parse();

	Check_Diagnostics(&Parsed.diagnostics, Path)?;

	let mut Collector = Languages_Collector { Text, Out:Vec::new() };

	Collector.visit_program(&Parsed.program);

	match Collector.Out.len() {
		1 => Ok(Collector.Out.remove(0)),

		0 => {
			Err(format!(
				"languages namespace object not found in {}",
				Path.display()
			))
		},

		Count => {
			Err(format!(
				"expected one languages namespace object in {}, found {}",
				Path.display(),
				Count
			))
		},
	}
}

/// Parse the exported namespace functions from `vscode.d.ts`.
fn Parse_API(Text:&str, Path:&Path) -> Result<Vec<API>, String> {
	let Allocator = Allocator::default();

	let Kind = Rest::Classify::SourceType::Fn(&Path.to_string_lossy());

	let Parsed = Parser::new(&Allocator, Text, Kind).parse();

	Check_Diagnostics(&Parsed.diagnostics, Path)?;

	let mut Found = false;

	let mut Out:Vec<API> = Vec::new();

	for Statement in &Parsed.program.body {
		if let Statement::TSExternalModuleDeclaration(Module) = Statement {
			if Module.id.value.as_str() != Some("vscode") {
				continue;
			}

			Found = true;

			if let Some(Body) = &Module.body {
				Module_API(Body, Text, &mut Out);
			}
		}
	}

	if !Found {
		return Err(format!(
			"declare module 'vscode' not found in {}",
			Path.display()
		));
	}

	Out.sort_by(|Left, Right| {
		Left.Namespace
			.cmp(&Right.Namespace)
			.then_with(|| Left.Name.cmp(&Right.Name))
	});

	Ok(Out)
}

/// Collects API functions from the `declare module 'vscode'` block.
fn Module_API(Body:&TSModuleBlock<'_>, Text:&str, Out:&mut Vec<API>) {
	for Statement in &Body.body {
		match Statement {
			Statement::ExportDeclaration(Export) => {
				match &Export.declaration {
					Declaration::TSNamespaceDeclaration(Namespace) => {
						Namespace_API(Namespace, Text, Out);
					},

					_ => {},
				}
			},

			Statement::TSNamespaceDeclaration(Namespace) => {
				Namespace_API(Namespace, Text, Out);
			},

			_ => {},
		}
	}
}

/// Collects exported functions from a namespace declaration body.
fn Namespace_API(
	Namespace:&TSNamespaceDeclaration<'_>,

	Text:&str,

	Out:&mut Vec<API>,
) {
	let Name = Namespace.id.name.to_string();

	Namespace_Body(&Name, &Namespace.body, Text, Out);
}

/// Walks a namespace body, descending nested namespaces with dotted names.
fn Namespace_Body(
	Namespace:&str,

	Body:&TSNamespaceDeclarationBody<'_>,

	Text:&str,

	Out:&mut Vec<API>,
) {
	match Body {
		TSNamespaceDeclarationBody::TSModuleBlock(Block) => {
			for Statement in &Block.body {
				if let Statement::ExportDeclaration(Export) = Statement {
					if let Declaration::FunctionDeclaration(Function) =
						&Export.declaration
					{
						Add_API(Namespace, Function, Text, Out);
					}
				}
			}
		},

		TSNamespaceDeclarationBody::TSNamespaceDeclaration(Nested) => {
			let Dotted = format!("{Namespace}.{}", Nested.id.name);

			Namespace_Body(&Dotted, &Nested.body, Text, Out);
		},
	}
}

/// Adds one exported function as an API method.
fn Add_API(
	Namespace:&str,

	Function:&Function<'_>,

	Text:&str,

	Out:&mut Vec<API>,
) {
	let Some(Name) = &Function.id else {
		return;
	};

	let Params = Params_API(Function, Text);

	let Returns = Function
		.return_type
		.as_deref()
		.map(|Annotation| Slice(Text, Annotation.type_annotation.span()))
		.unwrap_or_default();

	Out.push(API {
		Namespace:Namespace.to_string(),

		Name:Name.name.to_string(),

		Params,

		Returns,
	});
}

/// Reads the parameters of an API function, including a trailing rest
/// parameter.
fn Params_API(Function:&Function<'_>, Text:&str) -> Vec<API_Param> {
	let mut Params:Vec<API_Param> = Vec::new();

	for Param in &Function.params.items {
		Params.push(API_Param {
			Name:Pattern_Name(&Param.pattern, Text),

			Type:Param
				.type_annotation
				.as_deref()
				.map(|Annotation| {
					Slice(Text, Annotation.type_annotation.span())
				})
				.unwrap_or_default(),

			Optional:Param.optional,
		});
	}

	if let Some(Rest) = &Function.params.rest {
		Params.push(API_Param {
			Name:Pattern_Name(&Rest.rest.argument, Text),

			Type:Rest
				.type_annotation
				.as_deref()
				.map(|Annotation| {
					Slice(Text, Annotation.type_annotation.span())
				})
				.unwrap_or_default(),

			// A rest parameter accepts zero or more arguments, so callers may
			// omit it.
			Optional:true,
		});
	}

	Params
}

/// Reads an exact binding name, or the pattern text for a destructured
/// parameter.
fn Pattern_Name(Pattern:&BindingPattern<'_>, Text:&str) -> String {
	match Pattern {
		BindingPattern::BindingIdentifier(Identifier) => {
			Identifier.name.to_string()
		},

		_ => Slice(Text, Pattern.span()),
	}
}

/// Refuse a parse with diagnostics, naming the file and every diagnostic.
fn Check_Diagnostics<T:std::fmt::Display>(
	Diagnostics:&[T],

	Path:&Path,
) -> Result<(), String> {
	if Diagnostics.is_empty() {
		return Ok(());
	}

	let Errors:Vec<String> =
		Diagnostics.iter().map(|Each| Each.to_string()).collect();

	Err(format!("{}: parse errors: {}", Path.display(), Errors.join("; ")))
}

/// Parses TypeScript source with Rest/OXC and refuses diagnostics, naming the
/// file.
pub(crate) fn Check_Source(Text:&str, Path:&Path) -> Result<(), String> {
	let Allocator = Allocator::default();

	let Kind = Rest::Classify::SourceType::Fn(&Path.to_string_lossy());

	let Parsed = Parser::new(&Allocator, Text, Kind).parse();

	Check_Diagnostics(&Parsed.diagnostics, Path)
}

/// Collects the `ILanguageFeaturesService` interface declaration.
struct Interface_Collector<'a> {
	Text:&'a str,

	Out:Vec<Interface>,
}

impl<'a> Visit<'a> for Interface_Collector<'a> {
	fn visit_ts_interface_declaration(
		&mut self,

		It:&TSInterfaceDeclaration<'a>,
	) {
		if It.id.name.as_str() != "ILanguageFeaturesService" {
			return;
		}

		let Name = It.id.name.to_string();

		let mut Fields:Vec<Field> = Vec::new();

		let mut Methods:Vec<Method> = Vec::new();

		for Member in &It.body.body {
			match Member {
				TSSignature::TSPropertySignature(Property) => {
					Property_Field(Property, self.Text, &mut Fields);
				},

				TSSignature::TSMethodSignature(Method) => {
					Method_Signature(Method, self.Text, &Name, &mut Methods);
				},

				_ => {},
			}
		}

		self.Out.push(Interface { Name, Fields, Methods });
	}
}

/// Adds one `readonly <field>: LanguageFeatureRegistry<T>` field.
fn Property_Field(
	Property:&TSPropertySignature<'_>,

	Text:&str,

	Out:&mut Vec<Field>,
) {
	let Some(Name) = Key_Name(&Property.key) else {
		return;
	};

	let Some(Annotation) = &Property.type_annotation else {
		return;
	};

	if !Property.readonly || !Is_Registry(&Annotation.type_annotation) {
		return;
	}

	Out.push(Field {
		Name,

		Type:Slice(Text, Annotation.type_annotation.span()),

		Readonly:Property.readonly,
	});
}

/// Adds one interface method signature.
fn Method_Signature(
	Method:&TSMethodSignature<'_>,

	Text:&str,

	Namespace:&str,

	Out:&mut Vec<Method>,
) {
	let Some(Name) = Key_Name(&Method.key) else {
		return;
	};

	let Signature = Signature_Text(
		&Name,
		Method.params.span,
		Method.return_type.as_deref(),
		Text,
	);

	Out.push(Method {
		Name,

		Namespace:Namespace.to_string(),

		Signature,

		Targets:Vec::new(),
	});
}

/// Collects the `languages` namespace object and its `register*Provider`
/// methods.
struct Languages_Collector<'a> {
	Text:&'a str,

	Out:Vec<Vec<Method>>,
}

impl<'a> Visit<'a> for Languages_Collector<'a> {
	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		let BindingPattern::BindingIdentifier(Id) = &It.id else {
			walk::walk_variable_declarator(self, It);

			return;
		};

		if Id.name.as_str() != "languages" {
			walk::walk_variable_declarator(self, It);

			return;
		}

		let Some(Expression::ObjectExpression(Object)) = &It.init else {
			walk::walk_variable_declarator(self, It);

			return;
		};

		self.Out.push(Languages_Methods(Object, self.Text));
	}
}

/// Reads the `register*Provider` methods out of the `languages` object.
fn Languages_Methods(Object:&ObjectExpression<'_>, Text:&str) -> Vec<Method> {
	let mut Methods:Vec<Method> = Vec::new();

	for Property in &Object.properties {
		match Property {
			ObjectPropertyKind::MethodProperty(MethodProperty) => {
				let Some(Name) = Key_Name(&MethodProperty.key) else {
					continue;
				};

				if !Is_Register_Provider(&Name) {
					continue;
				}

				let Signature = Signature_Text(
					&Name,
					MethodProperty.value.params.span,
					MethodProperty.value.return_type.as_deref(),
					Text,
				);

				let mut Collector = Target_Collector { Targets:Vec::new() };

				if let Some(Body) = &MethodProperty.value.body {
					Collector.visit_function_body(Body);
				}

				Methods.push(Method {
					Name,

					Namespace:"languages".to_string(),

					Signature,

					Targets:Collector.Targets,
				});
			},

			ObjectPropertyKind::ObjectProperty(Property) => {
				let Some(Name) = Key_Name(&Property.key) else {
					continue;
				};

				if !Is_Register_Provider(&Name) {
					continue;
				}

				match &Property.value {
					Expression::ArrowFunctionExpression(Arrow) => {
						let Signature = Arrow_Signature(&Name, Arrow, Text);

						let mut Collector =
							Target_Collector { Targets:Vec::new() };

						Collector.visit_arrow_function_expression(Arrow);

						Methods.push(Method {
							Name,

							Namespace:"languages".to_string(),

							Signature,

							Targets:Collector.Targets,
						});
					},

					Expression::FunctionExpression(Function) => {
						let Signature = Signature_Text(
							&Name,
							Function.params.span,
							Function.return_type.as_deref(),
							Text,
						);

						let mut Collector =
							Target_Collector { Targets:Vec::new() };

						if let Some(Body) = &Function.body {
							Collector.visit_function_body(Body);
						}

						Methods.push(Method {
							Name,

							Namespace:"languages".to_string(),

							Signature,

							Targets:Collector.Targets,
						});
					},

					_ => {},
				}
			},

			_ => {},
		}
	}

	Methods
}

/// Builds an arrow-function method signature from its AST spans.
fn Arrow_Signature(
	Name:&str,

	Arrow:&ArrowFunctionExpression<'_>,

	Text:&str,
) -> String {
	Signature_Text(Name, Arrow.params.span, Arrow.return_type.as_deref(), Text)
}

/// Builds `<name><params><return>` with whitespace collapsed.
fn Signature_Text(
	Name:&str,

	ParamsSpan:oxc_span::Span,

	ReturnType:Option<&TSTypeAnnotation<'_>>,

	Text:&str,
) -> String {
	let Params = Slice(Text, ParamsSpan);

	let Params =
		if Params.starts_with('(') { Params } else { format!("({Params})") };

	let Params = Params_Compact(&Params);

	let Return = ReturnType
		.map(|Annotation| Slice(Text, Annotation.span))
		.unwrap_or_default();

	format!("{Name}{Params}{Return}")
}

/// Removes whitespace a multiline parameter list leaves just inside its
/// parentheses after `Slice` collapses whitespace.
fn Params_Compact(Params:&str) -> String {
	let mut Out = Params.to_string();

	if let Some(Rest) = Out.strip_prefix("( ") {
		Out = format!("({Rest}");
	}

	if let Some(Rest) = Out.strip_suffix(" )") {
		Out = format!("{Rest})");
	}

	Out
}

/// Collects `extHostLanguageFeatures.register*Provider` calls in a method
/// body.
struct Target_Collector {
	Targets:Vec<String>,
}

impl<'a> Visit<'a> for Target_Collector {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Expression::StaticMemberExpression(Member) = &It.callee {
			if let Expression::Identifier(Object) = &Member.object {
				let Name = Member.property.name.as_str();

				if Object.name.as_str() == "extHostLanguageFeatures"
					&& Is_Register_Provider(Name)
					&& !self.Targets.iter().any(|Each| Each == Name)
				{
					self.Targets.push(Name.to_string());
				}
			}
		}

		walk::walk_call_expression(self, It);
	}
}

/// Whether a type annotation is `LanguageFeatureRegistry<T>`.
fn Is_Registry(Type:&TSType<'_>) -> bool {
	let TSType::TSTypeReference(Reference) = Type else {
		return false;
	};

	if Reference.type_arguments.is_none() {
		return false;
	}

	match &Reference.type_name {
		TSTypeName::IdentifierReference(Name) => {
			Name.name.as_str() == "LanguageFeatureRegistry"
		},

		_ => false,
	}
}

/// Whether a method name is a `register*Provider` method.
fn Is_Register_Provider(Name:&str) -> bool {
	Name.starts_with("register") && Name.ends_with("Provider")
}

/// Reads an exact property key name from the AST.
fn Key_Name(Key:&PropertyKey<'_>) -> Option<String> {
	match Key {
		PropertyKey::StaticIdentifier(Ident) => Some(Ident.name.to_string()),

		PropertyKey::StaticStringLiteral(Literal) => {
			Literal.value.as_str().map(|Each| Each.to_string())
		},

		_ => None,
	}
}

/// Slices a source span with whitespace collapsed.
fn Slice(Text:&str, Span:oxc_span::Span) -> String {
	let Start = (Span.start as usize).min(Text.len());

	let End = (Span.end as usize).min(Text.len());

	if Start >= End {
		return String::new();
	}

	Text.get(Start..End)
		.unwrap_or("")
		.split_whitespace()
		.collect::<Vec<_>>()
		.join(" ")
}
