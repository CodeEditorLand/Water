//! # Policy::Source::Parse::Module::Expression::Infer_Var_Init: Infer_Var_Init
//!
//! ## Contract
//!
//! - `Infer_Var_Init(<Expression>) -> Option<Var_Init>`: infers a variable
//!   initializer shape.

pub fn Fn(Expression:&Expression<'_>) -> Option<Var_Init> {
	let Expression = Unwrap_Expression(Expression);

	match Expression {
		Expression::NewExpression(New) => {
			Some(Var_Init::New(Callee_Target(&New.callee)?))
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
						if let Expression::Identifier(ID) =
							Unwrap_Expression(Argument)
						{
							return Some(Var_Init::Get(ID.name.to_string()));
						}

						if let Some(Chain) = Callee_Target(Argument) {
							return Some(Var_Init::Get(
								Chain
									.rsplit('.')
									.next()
									.unwrap_or("")
									.to_string(),
							));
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
		New_Class_From_Expression::Fn as New_Class_From_Expression,
		Proxy_Key_From_Expression::Fn as Proxy_Key_From_Expression,
		Simple_Type_Name::Fn as Simple_Type_Name,
		Unwrap_Expression::Fn as Unwrap_Expression,
	},
	Extract::{
		Collect_Arrow_Function::Fn as Collect_Arrow_Function,
		Collect_Expression_Function::Fn as Collect_Expression_Function,
		Collect_Function_Body::Fn as Collect_Function_Body,
		Collect_Namespace_Object::Fn as Collect_Namespace_Object,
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
use self::Fn as Infer_Var_Init;
