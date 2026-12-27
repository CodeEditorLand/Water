//! # Policy::Source::Parse::Module::Collect::Command_Collector::Registration: Registration
//!
//! ## Contract
//!
//! - Leaf `Collect::Command_Collector::Registration` of
//!   `Policy::Source::Parse::Module`; the parent router contract applies.

impl<'a> Struct<'a> {
	pub(in crate::Source::Parse::Module) fn Registration(
		&mut self,

		Call:&CallExpression<'a>,
	) {
		let Some(First) = Call.arguments.first() else {
			return;
		};

		// Two-argument form: registerCommand(id, handler)
		if Call.arguments.len() >= 2 {
			let Some(ID) = self.Command_ID(First) else {
				return;
			};

			let Some(Handler_Arg) = Call.arguments.get(1) else {
				return;
			};

			if let Some(Handler) = self.Handler(Handler_Arg, &ID) {
				self.Registrations.push(Command_Registration {
					ID,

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

		let mut ID:Option<String> = None;

		let mut Handler:Option<Command_Handler> = None;

		for Property in &Object.properties {
			let ObjectPropertyKind::ObjectProperty(Property) = Property else {
				continue;
			};

			let Some(Key) = crate::Key_Name::Fn(&Property.key) else {
				continue;
			};

			if Key == "id" {
				ID = self.Expression_Command_ID(&Property.value);
			} else if Key == "handler" {
				Handler = self.Expression_Handler(&Property.value, "");
			}
		}

		if let (Some(ID), Some(Handler)) = (ID, Handler) {
			let Handler = match Handler {
				Command_Handler::Inline(Function) => {
					let mut Function = Function;

					Function.Name = format!("Command:{}", ID);

					Command_Handler::Inline(Function)
				},

				Command_Handler::Named(Name) => Command_Handler::Named(Name),
			};

			self.Registrations.push(Command_Registration {
				ID,

				Module:self.Path.clone(),

				Handler,
			});
		}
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
use super::Struct;
