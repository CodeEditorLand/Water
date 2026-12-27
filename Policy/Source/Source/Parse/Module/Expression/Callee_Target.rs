//! # Policy::Source::Parse::Module::Expression::Callee_Target: Callee_Target
//!
//! ## Contract
//!
//! - `Callee_Target(<Expression>) -> Option<String>`: extracts a call target
//!   chain.

pub fn Fn(Expression:&Expression<'_>) -> Option<String> {
	match Expression {
		Expression::Identifier(ID) => Some(ID.name.to_string()),

		Expression::ThisExpression(_) => Some("this".to_string()),

		Expression::StaticMemberExpression(Member) => {
			Some(format!(
				"{}.{}",
				Callee_Target(&Member.object)?,
				Member.property.name
			))
		},

		Expression::PrivateFieldExpression(Member) => {
			Some(format!(
				"{}.#{}",
				Callee_Target(&Member.object)?,
				Member.field.name
			))
		},

		Expression::ComputedMemberExpression(Member) => {
			let Object = Callee_Target(&Member.object)?;

			if let Expression::StringLiteral(Literal) = &Member.expression {
				Some(format!("{}.{}", Object, Literal.value.as_str()?))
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
use self::Fn as Callee_Target;
