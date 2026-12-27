//! # Policy::Source::Parse::Module::Extract::Collect_Function_Body: Collect_Function_Body
//!
//! ## Contract
//!
//! - Leaf `Extract::Collect_Function_Body` of `Policy::Source::Parse::Module`;
//!   the parent router contract applies.

pub(in crate::Source::Parse::Module) fn Fn<'a>(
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
		Collector.Returns.push(Facts_Of_Expression(Expression));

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
