//! # LibraryExtension::Synthetic::Codegen::Commands_Function: Commands Function
//!
//! ## Contract
//!
//! - Leaf `Commands_Function` of `LibraryExtension::Synthetic::Codegen`; the
//!   parent router contract applies.

/// Builds the command-registration function with one push per method.
pub(super) fn Fn<'a>(
	Methods:&[&Method],

	Allocator:&'a Allocator,
) -> Statement<'a> {
	let Builder = AstBuilder::new(Allocator);

	let Empty:Syntactic::TypeScript::Oxc::Vec<'a, ArrayExpressionElement<'a>> =
		Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

	let mut Body:Vec<Statement<'a>> = vec![Const_Statement::Fn(
		"Commands",
		super::Expression::Array_Expression::Fn(Empty, Allocator),
		Allocator,
	)];

	for Method in Methods {
		let Command = String_Expression::Fn(
			&format!("waterProbe.call.{}", Method.Name),
			Allocator,
		);

		let Surface = String_Expression::Fn(
			&format!("VSCodeAPI/languages/{}", Method.Name),
			Allocator,
		);

		let Caller = Member::Fn(
			Identifier::Fn("__WaterSyntheticCalls", Allocator),
			&Method.Name,
			Allocator,
		);

		let Handler = Arrow_Call::Fn(
			Identifier::Fn("__WaterSyntheticCall", Allocator),
			Arguments_Of::Fn(vec![Surface, Caller], Allocator),
			Allocator,
		);

		let Registered = Call_Expression::Fn(
			Member::Fn(
				Member::Fn(
					Identifier::Fn("VSCode", Allocator),
					"commands",
					Allocator,
				),
				"registerCommand",
				Allocator,
			),
			Arguments_Of::Fn(vec![Command, Handler], Allocator),
			Allocator,
		);

		Body.push(Expression_Statement::Fn(
			Call_Expression::Fn(
				Member::Fn(
					Identifier::Fn("Commands", Allocator),
					"push",
					Allocator,
				),
				Arguments_Of::Fn(vec![Registered], Allocator),
				Allocator,
			),
			Allocator,
		));
	}

	Body.push(Return_Statement::Fn(
		Identifier::Fn("Commands", Allocator),
		Allocator,
	));

	Function_Declaration::Fn("__WaterSyntheticCommands", Body, Allocator)
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::{
	ast::{
		Argument,
		ArrayExpressionElement,
		ArrowFunctionBody,
		BindingIdentifier,
		BindingPattern,
		Expression,
		FormalParameter,
		FormalParameterKind,
		FormalParameters,
		FunctionBody,
		FunctionType,
		ObjectPropertyKind,
		Program,
		PropertyKey,
		Statement,
		VariableDeclarationKind,
		VariableDeclarator,
	},
	builder::AstBuilder,
};
use Syntactic::TypeScript::Oxc::Codegen::Codegen;
use Syntactic::TypeScript::Oxc::{SPAN, SourceType};
use Schema::Schema::Shape::{Method::Struct as Method, Model::Struct as Model};

use super::{
	Expression::{
		Arguments_Of,
		Arrow_Call,
		Call_Expression,
		Identifier,
		Member,
		String_Expression,
	},
	Statement::{
		Const_Statement,
		Expression_Statement,
		Function_Declaration,
		Return_Statement,
	},
};
