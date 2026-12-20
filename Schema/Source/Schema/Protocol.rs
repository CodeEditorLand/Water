//! # Schema::Schema::Protocol: `extHost.protocol.ts` channel + signature model
//!
//! ## Contract
//!
//! - `Parse(<Text>, <Path>) -> Result<Protocol, String>`: parses
//!   `extHost.protocol.ts` with Rest/OXC and derives channels, aliases and
//!   shape method signatures.
//! - `Parse_Program(<Program>, <Text>, <Path>) -> Result<Protocol, String>`:
//!   derives the same protocol model from an already parsed AST without
//!   re-parsing, so callers collecting other module facts parse once.
//! - `Signature(<Method>, <Text>) -> Host_Method`: builds parameter and return
//!   facts from one `TSMethodSignature`.
//! - `Type_Name(<Name>) -> Option<String>`: reads an identifier or qualified
//!   type name's last segment.
//! - `Collect_Type_Names(<Type>, <Out>)`: recursively collects type reference
//!   names into `Out`.
//! - `MUST` read proxy identifiers from the `MainContext` object (`MainThreadX:
//!   createProxyIdentifier<MainThreadXShape>('MainThreadX')`), retaining the
//!   exact identifier string used at runtime.
//! - `MUST` record each `MainThread*Shape` method's parameter type names,
//!   return type names, `optionalThenable` and `void` shape flags.
//! - Refuses missing `MainContext` entries or a channel whose shape interface
//!   is missing (mechanism: `Result` naming the channel and shape).
//! - Refuses unparsable source (mechanism: `Result` naming the file and
//!   diagnostics).
//!
//! ## Limits
//!
//! - Only interfaces named `MainThread*` and containing `Shape` are collected.
//! - `MainContext` entries whose key does not start with `MainThread` (for
//!   example `ExtHost*` proxies) are ignored.
//! - Non-method interface members and unrecognized property values are skipped.

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use oxc_allocator::Allocator;
use oxc_ast::ast::{
	Argument,
	BindingPattern,
	CallExpression,
	Expression,
	FormalParameter,
	ObjectExpression,
	ObjectPropertyKind,
	PropertyKey,
	TSConditionalType,
	TSFunctionType,
	TSInterfaceDeclaration,
	TSIntersectionType,
	TSMethodSignature,
	TSSignature,
	TSTupleElement,
	TSType,
	TSTypeAnnotation,
	TSTypeName,
	TSTypeReference,
	TSUnionType,
	VariableDeclarator,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::{GetSpan, Span};
use serde::{Deserialize, Serialize};

/// The parsed proxy identifier table and channel signatures.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Protocol {
	/// Canonical channel identifier -> channel info.
	#[serde(default)]
	pub Channels:BBTreeMap<String, Channel>,

	/// Context key / alias -> canonical channel identifier.
	#[serde(default)]
	pub Aliases:BBTreeMap<String, String>,
}

/// One `MainThread*` channel with its shape methods.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Channel {
	/// Canonical channel identifier.
	pub Name:String,

	/// Context key used to obtain the proxy.
	pub Context_Key:String,

	/// Shape interface name backing the channel.
	pub Shape:String,

	/// Method name -> parsed host method signature.
	#[serde(default)]
	pub Methods:BBTreeMap<String, Host_Method>,
}

/// A parsed host channel method signature from `extHost.protocol.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Host_Method {
	/// Canonical host channel identifier.
	pub Channel:String,

	/// Host method name (`$...`).
	pub Method:String,

	/// Compact type text per parameter, in declaration order.
	#[serde(default)]
	pub Params:Vec<String>,

	/// All type reference names found in parameter types, sorted/deduped.
	#[serde(default)]
	pub Param_Types:BBTreeSet<String>,

	/// Compact return type text.
	pub Return:String,

	/// All type reference names found in the return type.
	#[serde(default)]
	pub Return_Names:BBTreeSet<String>,

	/// Return is `Thenable<T | undefined>` / `Promise<T | undefined>`.
	pub Return_Optional_Thenable:bool,

	/// Return is `void` / `Thenable<void>` / `Promise<void>`.
	pub Return_Void:bool,
}

/// Parses `extHost.protocol.ts` into the protocol model.
///
/// # Errors
///
/// Returns an `Err` naming the file and diagnostics when the source does not
/// parse, when `MainContext` proxy identifiers are absent, or when a channel's
/// shape interface is missing.
pub fn Parse(Text:&str, Path:&std::path::Path) -> Result<Protocol, String> {
	let Allocator = Allocator::default();

	let Kind = Rest::Classify::SourceType::Fn(&Path.to_string_lossy());

	let Parsed = Parser::new(&Allocator, Text, Kind).parse();

	if !Parsed.diagnostics.is_empty() {
		let Errors:Vec<String> =
			Parsed.diagnostics.iter().map(|Each| Each.to_string()).collect();

		return Err(format!(
			"{}: parse errors: {}",
			Path.display(),
			Errors.join("; ")
		));
	}

	Parse_Program(&Parsed.program, Text, Path)
}

/// Derives the protocol model from an already parsed `Program`.
///
/// # Errors
///
/// Returns an `Err` naming the file when `MainContext` proxy identifiers are
/// absent or when a channel's shape interface is missing.
pub fn Parse_Program<'a>(
	Program:&oxc_ast::ast::Program<'a>,

	Text:&'a str,

	Path:&std::path::Path,
) -> Result<Protocol, String> {
	let mut Collector = Protocol_Collector {
		Text,

		Interfaces:BBTreeMap::new(),

		Entries:Vec::new(),
	};

	Collector.visit_program(Program);

	if Collector.Entries.is_empty() {
		return Err(format!(
			"MainContext proxy identifiers not found in {}",
			Path.display()
		));
	}

	let mut Protocol = Protocol::default();

	for (Context_Key, Shape, Name) in Collector.Entries {
		let Methods =
			Collector.Interfaces.get(&Shape).cloned().ok_or_else(|| {
				format!(
					"{}: shape interface {} for channel {} not found",
					Path.display(),
					Shape,
					Name
				)
			})?;

		let mut Channel_Methods = BBTreeMap::new();

		for (Method_Name, mut Signature) in Methods {
			Signature.Channel = Name.clone();

			Signature.Method = Method_Name.clone();

			Channel_Methods.insert(Method_Name, Signature);
		}

		Protocol.Channels.insert(
			Name.clone(),
			Channel {
				Name:Name.clone(),

				Context_Key:Context_Key.clone(),

				Shape,

				Methods:Channel_Methods,
			},
		);

		Protocol.Aliases.insert(Context_Key, Name.clone());

		Protocol.Aliases.insert(Name.clone(), Name);
	}

	Ok(Protocol)
}

/// Collects shape interfaces and `MainContext` entries.
struct Protocol_Collector<'a> {
	Text:&'a str,

	Interfaces:BBTreeMap<String, BBTreeMap<String, Host_Method>>,

	Entries:Vec<(String, String, String)>,
}

impl<'a> Visit<'a> for Protocol_Collector<'a> {
	/// Collects `MainThread*Shape` interface method signatures.
	fn visit_ts_interface_declaration(
		&mut self,

		It:&TSInterfaceDeclaration<'a>,
	) {
		let Name = It.id.name.to_string();

		if !Name.starts_with("MainThread") || !Name.contains("Shape") {
			return;
		}

		let mut Methods:BBTreeMap<String, Host_Method> = BBTreeMap::new();

		for Member in &It.body.body {
			let TSSignature::TSMethodSignature(Method) = Member else {
				continue;
			};

			let Some(Method_Name) = super::Key_Name(&Method.key) else {
				continue;
			};

			Methods.insert(Method_Name, Signature(Method, self.Text));
		}

		self.Interfaces.insert(Name.clone(), Methods);
	}

	/// Finds the `MainContext` object and collects its proxy identifiers.
	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		let BindingPattern::BindingIdentifier(Id) = &It.id else {
			walk::walk_variable_declarator(self, It);

			return;
		};

		if Id.name.as_str() != "MainContext" {
			walk::walk_variable_declarator(self, It);

			return;
		}

		let Some(Expression::ObjectExpression(Object)) = &It.init else {
			walk::walk_variable_declarator(self, It);

			return;
		};

		Self::Main_Context(Object, &mut self.Entries);
	}
}

impl<'a> Protocol_Collector<'a> {
	/// Reads `key: createProxyIdentifier<Shape>('Name')` entries.
	fn Main_Context(
		Object:&ObjectExpression<'a>,

		Out:&mut Vec<(String, String, String)>,
	) {
		for Property in &Object.properties {
			let ObjectPropertyKind::ObjectProperty(Property) = Property else {
				continue;
			};

			let Some(Context_Key) = super::Key_Name(&Property.key) else {
				continue;
			};

			if !Context_Key.starts_with("MainThread") {
				continue;
			}

			let Expression::CallExpression(Call) = &Property.value else {
				continue;
			};

			let Some(Shape) = Shape_Argument(Call) else {
				continue;
			};

			let Some(Name) = String_Argument(Call) else {
				continue;
			};

			Out.push((Context_Key, Shape, Name));
		}
	}
}

/// Reads the shape type argument from `createProxyIdentifier<Shape>('Name')`.
fn Shape_Argument(Call:&CallExpression<'_>) -> Option<String> {
	let Arguments = Call.type_arguments.as_ref()?;

	let First = Arguments.params.first()?;

	let TSType::TSTypeReference(Reference) = First else {
		return None;
	};

	Type_Name(&Reference.type_name)
}

/// Reads the first string literal argument from
/// `createProxyIdentifier('Name')`.
fn String_Argument(Call:&CallExpression<'_>) -> Option<String> {
	let First = Call.arguments.first()?;

	let Argument::StringLiteral(Literal) = First else {
		return None;
	};

	Literal.value.as_str().map(|Each| Each.to_string())
}

/// Builds a host method signature from a `TSMethodSignature`.
pub fn Signature(Method:&TSMethodSignature<'_>, Text:&str) -> Host_Method {
	let mut Params:Vec<String> = Vec::new();

	let mut Param_Types:BBTreeSet<String> = BBTreeSet::new();

	for Param in &Method.params.items {
		Param_Signature(Param, Text, &mut Params, &mut Param_Types);
	}

	if let Some(Rest) = &Method.params.rest {
		let mut Names = BBTreeSet::new();

		if let Some(Annotation) = &Rest.type_annotation {
			Collect_Type_Names(&Annotation.type_annotation, &mut Names);

			Params.push(super::Slice(Text, Annotation.type_annotation.span()));
		}

		Param_Types.extend(Names);
	}

	let (Return, Return_Names, Return_Optional_Thenable, Return_Void) =
		Return_Signature(Method.return_type.as_deref(), Text);

	Host_Method {
		Channel:String::new(),

		Method:String::new(),

		Params,

		Param_Types,

		Return,

		Return_Names,

		Return_Optional_Thenable,

		Return_Void,
	}
}

/// Adds one parameter's compact type text and type reference names.
fn Param_Signature(
	Param:&FormalParameter<'_>,

	Text:&str,

	Params:&mut Vec<String>,

	Types:&mut BBTreeSet<String>,
) {
	let Some(Annotation) = Param.type_annotation.as_deref() else {
		Params.push(String::new());

		return;
	};

	Params.push(super::Slice(Text, Annotation.type_annotation.span()));

	Collect_Type_Names(&Annotation.type_annotation, Types);
}

/// Builds return type facts from the return annotation.
fn Return_Signature(
	Annotation:Option<&TSTypeAnnotation<'_>>,

	Text:&str,
) -> (String, BBTreeSet<String>, bool, bool) {
	let Some(Annotation) = Annotation else {
		return (String::new(), BBTreeSet::new(), false, false);
	};

	let Type = &Annotation.type_annotation;

	let mut Names = BBTreeSet::new();

	Collect_Type_Names(Type, &mut Names);

	let Text_Value = super::Slice(Text, Type.span());

	let Optional_Thenable =
		Thenable_Argument(Type).is_some_and(|Argument| Has_Undefined(Argument));

	let Void =
		Void_Like(Type) || Thenable_Argument(Type).is_some_and(Void_Like);

	(Text_Value, Names, Optional_Thenable, Void)
}

/// Returns the first type argument of `Thenable<T>` / `Promise<T>`.
fn Thenable_Argument<'a>(Type:&'a TSType<'a>) -> Option<&'a TSType<'a>> {
	let TSType::TSTypeReference(Reference) = Type else {
		return None;
	};

	let Name = Type_Name(&Reference.type_name)?;

	if Name != "Thenable" && Name != "Promise" {
		return None;
	}

	Reference.type_arguments.as_ref()?.params.first()
}

/// Whether a type is `undefined` or a union containing `undefined`.
fn Has_Undefined(Type:&TSType<'_>) -> bool {
	match Type {
		TSType::TSUndefinedKeyword(_) => true,

		TSType::TSUnionType(Union) => Union.types.iter().any(Has_Undefined),

		TSType::TSParenthesizedType(Paren) => {
			Has_Undefined(&Paren.type_annotation)
		},

		_ => false,
	}
}

/// Whether a type is `void`, or a union of only `void`/`undefined`.
fn Void_Like(Type:&TSType<'_>) -> bool {
	match Type {
		TSType::TSVoidKeyword(_) => true,

		TSType::TSUndefinedKeyword(_) => true,

		TSType::TSUnionType(Union) => Union.types.iter().all(Void_Like),

		TSType::TSParenthesizedType(Paren) => Void_Like(&Paren.type_annotation),

		_ => false,
	}
}

/// Reads a type name from an identifier or qualified name (last segment).
pub fn Type_Name(Name:&TSTypeName<'_>) -> Option<String> {
	match Name {
		TSTypeName::IdentifierReference(Id) => Some(Id.name.to_string()),

		TSTypeName::QualifiedName(Qualified) => {
			Some(Qualified.right.name.to_string())
		},

		_ => None,
	}
}

/// Collects type reference names recursively from a type node.
pub fn Collect_Type_Names(Type:&TSType<'_>, Out:&mut BBTreeSet<String>) {
	match Type {
		TSType::TSTypeReference(Reference) => {
			if let Some(Name) = Type_Name(&Reference.type_name) {
				Out.insert(Name);
			}

			if let Some(Arguments) = &Reference.type_arguments {
				for Param in &Arguments.params {
					Collect_Type_Names(Param, Out);
				}
			}
		},

		TSType::TSUnionType(Union) => {
			Collect_Union_Names(Union, Out);
		},

		TSType::TSIntersectionType(Intersection) => {
			Collect_Intersection_Names(Intersection, Out);
		},

		TSType::TSArrayType(Array) => {
			Collect_Type_Names(&Array.element_type, Out);
		},

		TSType::TSTypeOperatorType(Operator) => {
			Collect_Type_Names(&Operator.type_annotation, Out);
		},

		TSType::TSParenthesizedType(Paren) => {
			Collect_Type_Names(&Paren.type_annotation, Out);
		},

		TSType::TSTypeLiteral(Literal) => {
			for Member in &Literal.members {
				match Member {
					TSSignature::TSPropertySignature(Property) => {
						if let Some(Annotation) = &Property.type_annotation {
							Collect_Type_Names(
								&Annotation.type_annotation,
								Out,
							);
						}
					},

					TSSignature::TSMethodSignature(Method) => {
						for Param in &Method.params.items {
							if let Some(Annotation) = &Param.type_annotation {
								Collect_Type_Names(
									&Annotation.type_annotation,
									Out,
								);
							}
						}

						if let Some(Annotation) = &Method.return_type {
							Collect_Type_Names(
								&Annotation.type_annotation,
								Out,
							);
						}
					},

					_ => {},
				}
			}
		},

		TSType::TSTupleType(Tuple) => {
			for Element in &Tuple.element_types {
				if let Some(Type) = Element.as_ts_type() {
					Collect_Type_Names(Type, Out);
				}
			}
		},

		TSType::TSConditionalType(Conditional) => {
			Collect_Conditional_Names(Conditional, Out);
		},

		TSType::TSIndexedAccessType(Indexed) => {
			Collect_Type_Names(&Indexed.object_type, Out);

			Collect_Type_Names(&Indexed.index_type, Out);
		},

		TSType::TSFunctionType(Function) => {
			Collect_Function_Names(Function, Out);
		},

		_ => {},
	}
}

/// Collects names from every member of a union type.
fn Collect_Union_Names(Union:&TSUnionType<'_>, Out:&mut BBTreeSet<String>) {
	for Each in &Union.types {
		Collect_Type_Names(Each, Out);
	}
}

/// Collects names from every member of an intersection type.
fn Collect_Intersection_Names(
	Intersection:&TSIntersectionType<'_>,

	Out:&mut BBTreeSet<String>,
) {
	for Each in &Intersection.types {
		Collect_Type_Names(Each, Out);
	}
}

/// Collects names from all four branches of a conditional type.
fn Collect_Conditional_Names(
	Conditional:&TSConditionalType<'_>,

	Out:&mut BBTreeSet<String>,
) {
	Collect_Type_Names(&Conditional.check_type, Out);

	Collect_Type_Names(&Conditional.extends_type, Out);

	Collect_Type_Names(&Conditional.true_type, Out);

	Collect_Type_Names(&Conditional.false_type, Out);
}

/// Collects names from a function type's parameters and return type.
fn Collect_Function_Names(
	Function:&TSFunctionType<'_>,

	Out:&mut BBTreeSet<String>,
) {
	for Param in &Function.params.items {
		if let Some(Annotation) = &Param.type_annotation {
			Collect_Type_Names(&Annotation.type_annotation, Out);
		}
	}

	Collect_Type_Names(&Function.return_type.type_annotation, Out);
}
