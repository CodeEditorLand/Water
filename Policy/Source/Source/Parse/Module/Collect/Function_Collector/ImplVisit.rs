//! # Policy::Source::Parse::Module::Collect::Function_Collector::ImplVisit: Impl
//!
//! ## Contract
//!
//! - Leaf `Collect::Function_Collector::ImplVisit` of
//!   `Policy::Source::Parse::Module`; the parent router contract applies.

impl<'a> Visit<'a> for Struct<'a> {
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
		if let BindingPattern::BindingIdentifier(ID) = &It.id {
			let Name = ID.name.to_string();

			if let Some(Init) = &It.init {
				self.Var_Inits.insert(Name.clone(), Facts_Of_Expression(Init));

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

		It:&Syntactic::TypeScript::Oxc::Ast::ast::AssignmentExpression<'a>,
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

		It:&Syntactic::TypeScript::Oxc::Ast::ast::ReturnStatement<'a>,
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
