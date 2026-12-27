//! # LibraryExtension::Synthetic::Codegen::Statements: Statements
//!
//! ## Contract
//!
//! - Leaf `Statements` of `LibraryExtension::Synthetic::Codegen`; the parent
//!   router contract applies.

/// Builds every schema-derived statement in source order.
pub(super) fn Fn<'a>(
	Model:&Model,

	Methods:&[&Method],

	Allocator:&'a Allocator,
) -> Result<Vec<Statement<'a>>, String> {
	let Builder = AstBuilder::new(Allocator);

	let mut Out:Vec<Statement<'a>> = Vec::new();

	for Method in Methods {
		let mut Params = Parse::Params(Method)?;

		if let Some(API) = Model.API.iter().find(|Entry| {
			Entry.Namespace == Method.Namespace && Entry.Name == Method.Name
		}) {
			if Params.len() > API.Params.len() {
				Params = &Params[..API.Params.len()];
			}
		}

		let mut Arguments:Syntactic::TypeScript::Oxc::Vec<'a, Argument<'a>> =
			Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

		for Param in Params {
			Arguments.push(Parse::Sample_Arg::Fn(Param, Allocator));
		}

		let Callee = Member::Fn(
			Member::Fn(
				Identifier::Fn("VSCode", Allocator),
				"languages",
				Allocator,
			),
			&Method.Name,
			Allocator,
		);

		let Call = Call_Expression::Fn(Callee, Arguments, Allocator);

		Out.push(Function_Declaration::Fn(
			&format!("__WaterSynthetic_{}", Method.Name),
			vec![Return_Statement::Fn(Call, Allocator)],
			Allocator,
		));
	}

	let Comment_Controller =
		crate::Synthetic::Package::Comment_Controller::Fn(Model);

	if let Some(Controller) = Comment_Controller {
		let mut Arguments:Syntactic::TypeScript::Oxc::Vec<'a, Argument<'a>> =
			Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

		for Param in &Controller.Params {
			Arguments.push(Parse::API_Arg::Fn(Param, Allocator));
		}

		let Callee = Member::Fn(
			Member::Fn(
				Identifier::Fn("VSCode", Allocator),
				"comments",
				Allocator,
			),
			"createCommentController",
			Allocator,
		);

		let Create = Const_Statement::Fn(
			"Controller",
			Call_Expression::Fn(Callee, Arguments, Allocator),
			Allocator,
		);

		let Dispose = Expression_Statement::Fn(
			Call_Expression::Fn(
				Identifier::Fn("__WaterSyntheticDispose", Allocator),
				Arguments_Of::Fn(
					vec![Identifier::Fn("Controller", Allocator)],
					Allocator,
				),
				Allocator,
			),
			Allocator,
		);

		let Return = Return_Statement::Fn(
			Identifier::Fn("Controller", Allocator),
			Allocator,
		);

		Out.push(Function_Declaration::Fn(
			super::Comments::Function::Const,
			vec![Create, Dispose, Return],
			Allocator,
		));
	}

	let mut Method_Items:Syntactic::TypeScript::Oxc::Vec<'a, ArrayExpressionElement<'a>> =
		Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

	for Method in Methods {
		Method_Items.push(ArrayExpressionElement::from(String_Expression::Fn(
			&Method.Name,
			Allocator,
		)));
	}

	Out.push(Const_Statement::Fn(
		"__WaterSyntheticMethods",
		Array_Expression::Fn(Method_Items, Allocator),
		Allocator,
	));

	let mut Call_Properties:Syntactic::TypeScript::Oxc::Vec<'a, ObjectPropertyKind<'a>> =
		Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

	for Method in Methods {
		Call_Properties.push(ObjectPropertyKind::new_object_property(
			SPAN,
			PropertyKey::new_static_identifier(
				SPAN,
				Allocator.alloc_str(&Method.Name),
				&Builder,
			),
			Identifier::Fn(
				&format!("__WaterSynthetic_{}", Method.Name),
				Allocator,
			),
			false,
			&Builder,
		));
	}

	Out.push(Const_Statement::Fn(
		"__WaterSyntheticCalls",
		Object_Expression::Fn(Call_Properties, Allocator),
		Allocator,
	));

	let mut Extra_Properties:Syntactic::TypeScript::Oxc::Vec<'a, ObjectPropertyKind<'a>> =
		Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

	if Comment_Controller.is_some() {
		Extra_Properties.push(ObjectPropertyKind::new_object_property(
			SPAN,
			PropertyKey::new_static_string_literal(
				SPAN,
				Allocator.alloc_str(super::Comments::Surface::Const),
				None,
				&Builder,
			),
			Identifier::Fn(super::Comments::Function::Const, Allocator),
			false,
			&Builder,
		));
	}

	Out.push(Const_Statement::Fn(
		"__WaterSyntheticExtras",
		Object_Expression::Fn(Extra_Properties, Allocator),
		Allocator,
	));

	Out.push(Commands_Function::Fn(Methods, Allocator));

	Ok(Out)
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
	Commands_Function,
	Expression::{
		Arguments_Of,
		Array_Expression,
		Call_Expression,
		Identifier,
		Member,
		Object_Expression,
		String_Expression,
	},
	Statement::{
		Const_Statement,
		Expression_Statement,
		Function_Declaration,
		Return_Statement,
	},
};
use crate::Synthetic::Parse;
