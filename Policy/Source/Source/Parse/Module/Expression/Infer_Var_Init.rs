//! # Policy::Source::Parse::Module::Expression::Infer_Var_Init: Infer_Var_Init
//!
//! ## Contract
//!
//! - `Infer_Var_Init(<Expression>) -> Option<Var_Init>`: infers a variable
//!   initializer shape.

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
use oxc_span::GetSpan;
use oxc_syntax::scope::ScopeFlags;
use Schema::Schema::Protocol::Signature::Type_Name::Fn as Type_Name;
use crate::Source::Parse::Module::Data::Import::Struct as Import;
use crate::Source::Parse::Module::Data::Var_Init::Enum as Var_Init;
use crate::Source::Parse::Module::Data::Call::Struct as Call;
use crate::Source::Parse::Module::Data::Function::Struct as Function;
use crate::Source::Parse::Module::Data::Class::Struct as Class;
use crate::Source::Parse::Module::Data::Module::Struct as Module;
use crate::Source::Parse::Module::Data::Command_Registration::Struct as Command_Registration;
use crate::Source::Parse::Module::Data::Command_Handler::Enum as Command_Handler;
use crate::Source::Parse::Module::Parse::Parse::Fn as Parse;
use crate::Source::Parse::Module::Parse::Parse_Commands::Fn as Parse_Commands;
use crate::Source::Parse::Module::Parse::Parse_Protocol::Fn as Parse_Protocol;
use crate::Source::Parse::Module::Parse::Parse_Module_Program::Fn as Parse_Module_Program;
use crate::Source::Parse::Module::Collect::Structure_Collector::Struct as Structure_Collector;
use crate::Source::Parse::Module::Extract::Collect_Namespace_Object::Fn as Collect_Namespace_Object;
use crate::Source::Parse::Module::Extract::Collect_Function_Body::Fn as Collect_Function_Body;
use crate::Source::Parse::Module::Extract::Collect_Arrow_Function::Fn as Collect_Arrow_Function;
use crate::Source::Parse::Module::Extract::Collect_Expression_Function::Fn as Collect_Expression_Function;
use crate::Source::Parse::Module::Collect::Function_Collector::Struct as Function_Collector;
use crate::Source::Parse::Module::Collect::Facts::Struct as Facts;
use crate::Source::Parse::Module::Extract::Compute_Return_Used::Fn as Compute_Return_Used;
use crate::Source::Parse::Module::Extract::Facts_Of_Expression::Fn as Facts_Of_Expression;
use crate::Source::Parse::Module::Collect::Facts_Collector::Struct as Facts_Collector;
use crate::Source::Parse::Module::Extract::Service_Accessor_Interface::Fn as Service_Accessor_Interface;
use crate::Source::Parse::Module::Extract::Service_Accessor_Target::Fn as Service_Accessor_Target;
use crate::Source::Parse::Module::Expression::Callee_Target::Fn as Callee_Target;
use crate::Source::Parse::Module::Expression::Assignment_Target_Chain::Fn as Assignment_Target_Chain;
use crate::Source::Parse::Module::Expression::Proxy_Key_From_Expression::Fn as Proxy_Key_From_Expression;
use crate::Source::Parse::Module::Expression::Argument_Expression::Fn as Argument_Expression;
use crate::Source::Parse::Module::Expression::Unwrap_Expression::Fn as Unwrap_Expression;
use crate::Source::Parse::Module::Expression::New_Class_From_Expression::Fn as New_Class_From_Expression;
use crate::Source::Parse::Module::Expression::Simple_Type_Name::Fn as Simple_Type_Name;
use crate::Source::Parse::Module::Extract::Type_Query_Name::Fn as Type_Query_Name;
use crate::Source::Parse::Module::Extract::Module_Export_Name::Fn as Module_Export_Name;
use crate::Source::Parse::Module::Extract::Param_Name::Fn as Param_Name;
use crate::Source::Parse::Module::Collect::Command_Collector::Struct as Command_Collector;
use self::Fn as Infer_Var_Init;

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
