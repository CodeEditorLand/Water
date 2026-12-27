//! # Policy::Source::Parse::Module::Extract::Collect_Namespace_Object: Collect_Namespace_Object
//!
//! ## Contract
//!
//! - Leaf `Extract::Collect_Namespace_Object` of
//!   `Policy::Source::Parse::Module`; the parent router contract applies.

pub(in crate::Source::Parse::Module) fn Fn(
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

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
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
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::GetSpan;
use Syntactic::TypeScript::Oxc::Syntax::scope::ScopeFlags;
use Schema::Schema::Protocol::Signature::Type_Name::Fn as Type_Name;

use crate::Source::Parse::Module::{
	Collect::{
		Command_Collector::Struct as Command_Collector,
		Facts::Struct as Facts,
		Facts_Collector::Struct as Facts_Collector,
		Function_Collector::Struct as Function_Collector,
		Structure_Collector::Struct as Structure_Collector,
	},
	Data::{
		Call::Struct as Call,
		Class::Struct as Class,
		Command_Handler::Enum as Command_Handler,
		Command_Registration::Struct as Command_Registration,
		Function::Struct as Function,
		Import::Struct as Import,
		Module::Struct as Module,
		Var_Init::Enum as Var_Init,
	},
	Expression::{
		Argument_Expression::Fn as Argument_Expression,
		Assignment_Target_Chain::Fn as Assignment_Target_Chain,
		Callee_Target::Fn as Callee_Target,
		Infer_Var_Init::Fn as Infer_Var_Init,
		New_Class_From_Expression::Fn as New_Class_From_Expression,
		Proxy_Key_From_Expression::Fn as Proxy_Key_From_Expression,
		Simple_Type_Name::Fn as Simple_Type_Name,
		Unwrap_Expression::Fn as Unwrap_Expression,
	},
	Extract::{
		Collect_Arrow_Function::Fn as Collect_Arrow_Function,
		Collect_Expression_Function::Fn as Collect_Expression_Function,
		Collect_Function_Body::Fn as Collect_Function_Body,
		Compute_Return_Used::Fn as Compute_Return_Used,
		Facts_Of_Expression::Fn as Facts_Of_Expression,
		Module_Export_Name::Fn as Module_Export_Name,
		Param_Name::Fn as Param_Name,
		Service_Accessor_Interface::Fn as Service_Accessor_Interface,
		Service_Accessor_Target::Fn as Service_Accessor_Target,
		Type_Query_Name::Fn as Type_Query_Name,
	},
	Parse::{
		Parse::Fn as Parse,
		Parse_Commands::Fn as Parse_Commands,
		Parse_Module_Program::Fn as Parse_Module_Program,
		Parse_Protocol::Fn as Parse_Protocol,
	},
};
