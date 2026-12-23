//! # LibraryExtension::Synthetic::Codegen: OXC AST generation for the synthetic section
//!
//! ## Contract
//!
//! - `Middle(<Model>, <Methods>) -> Result<String, String>` builds the
//!   schema-derived section of `extension.js` as OXC AST statements and renders
//!   them through `oxc_codegen`: one call-site function per method calling
//!   `VSCode.languages.<Method>(<sample args>)`, the optional
//!   `comments.createCommentController` call site, the
//!   `__WaterSyntheticMethods` array, the `__WaterSyntheticCalls` map, the
//!   `__WaterSyntheticExtras` map and the `__WaterSyntheticCommands`
//!   registration function.
//! - `Validate(<Text>) -> Result<(), String>` parses the assembled synthetic
//!   section through `Syntactic::TypeScript::Parse` as CommonJS and refuses
//!   every parse diagnostic.
//! - `MUST` build every generated expression as an OXC AST node and render it
//!   through `oxc_codegen`; no TypeScript text is hand-printed here (mechanism:
//!   `Codegen::new().build`).
//! - `MUST` derive each call site's sample arguments from the structured schema
//!   parameters through `Parse::Sample_Arg` / `Parse::API_Arg` (mechanism:
//!   `Parse::Params`).
//! - Refuses an incomplete schema parameter (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Emits only the generated middle section; the compiled helper, provider,
//!   runner and wrapper fragments stay authored `.ts` files compiled by
//!   `Compile::Probe!` and are concatenated by `Synthetic::Text_Of`.
//! - Uses the OXC AST/codegen directly rather than the TypeScript `Model::Patch`
//!   renderer because the generated call-site and command functions are
//!   function declarations, which the `Patch` const/type/interface shape does
//!   not express.
//! - A method whose `Model.API` first overload has fewer parameters is
//!   truncated to that overload's length, matching the typed-args map.
//!
//! Because: the schema-derived calls, maps and command registration are typed
//! OXC AST nodes rendered by the one OXC code generator, so the generator never
//! splices TypeScript text.

use oxc_allocator::Allocator;
use oxc_ast::{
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
use oxc_codegen::Codegen;
use oxc_span::{SPAN, SourceType};
use Schema::Schema::{Method, Model};
use Syntactic::TypeScript::Parse as Shared_Parse;

use super::Parse;

/// Synthetic function name for the schema-derived comments controller call.
const Comments_Function:&str =
	"__WaterSynthetic_CommentsCreateCommentController";

/// Exact recorded surface for the schema-derived comments controller call.
const Comments_Surface:&str = "VSCodeAPI/comments/createCommentController";

/// Renders the schema-derived middle section of `extension.js` through OXC.
///
/// # Errors
///
/// Returns an incomplete-parameter refusal from `Parse::Params`.
pub(super) fn Middle(
	Model:&Model,

	Methods:&[&Method],
) -> Result<String, String> {
	let Allocator = Allocator::default();

	let Built = Statements(Model, Methods, &Allocator)?;

	Ok(Render(Built, &Allocator))
}

/// Builds every schema-derived statement in source order.
fn Statements<'a>(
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

		let mut Arguments:oxc_allocator::Vec<'a, Argument<'a>> =
			oxc_allocator::Vec::new_in(&Builder);

		for Param in Params {
			Arguments.push(Parse::Sample_Arg(Param, Allocator));
		}

		let Callee = Member(
			Member(Identifier("VSCode", Allocator), "languages", Allocator),
			&Method.Name,
			Allocator,
		);

		let Call = Call_Expression(Callee, Arguments, Allocator);

		Out.push(Function_Declaration(
			&format!("__WaterSynthetic_{}", Method.Name),
			vec![Return_Statement(Call, Allocator)],
			Allocator,
		));
	}

	let Comment_Controller = super::Package::Comment_Controller(Model);

	if let Some(Controller) = Comment_Controller {
		let mut Arguments:oxc_allocator::Vec<'a, Argument<'a>> =
			oxc_allocator::Vec::new_in(&Builder);

		for Param in &Controller.Params {
			Arguments.push(Parse::API_Arg(Param, Allocator));
		}

		let Callee = Member(
			Member(Identifier("VSCode", Allocator), "comments", Allocator),
			"createCommentController",
			Allocator,
		);

		let Create = Const_Statement(
			"Controller",
			Call_Expression(Callee, Arguments, Allocator),
			Allocator,
		);

		let Dispose = Expression_Statement(
			Call_Expression(
				Identifier("__WaterSyntheticDispose", Allocator),
				Arguments_Of(
					vec![Identifier("Controller", Allocator)],
					Allocator,
				),
				Allocator,
			),
			Allocator,
		);

		let Return =
			Return_Statement(Identifier("Controller", Allocator), Allocator);

		Out.push(Function_Declaration(
			Comments_Function,
			vec![Create, Dispose, Return],
			Allocator,
		));
	}

	let mut Method_Items:oxc_allocator::Vec<'a, ArrayExpressionElement<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	for Method in Methods {
		Method_Items.push(ArrayExpressionElement::from(String_Expression(
			&Method.Name,
			Allocator,
		)));
	}

	Out.push(Const_Statement(
		"__WaterSyntheticMethods",
		Array_Expression(Method_Items, Allocator),
		Allocator,
	));

	let mut Call_Properties:oxc_allocator::Vec<'a, ObjectPropertyKind<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	for Method in Methods {
		Call_Properties.push(ObjectPropertyKind::new_object_property(
			SPAN,
			PropertyKey::new_static_identifier(
				SPAN,
				Allocator.alloc_str(&Method.Name),
				&Builder,
			),
			Identifier(&format!("__WaterSynthetic_{}", Method.Name), Allocator),
			false,
			&Builder,
		));
	}

	Out.push(Const_Statement(
		"__WaterSyntheticCalls",
		Object_Expression(Call_Properties, Allocator),
		Allocator,
	));

	let mut Extra_Properties:oxc_allocator::Vec<'a, ObjectPropertyKind<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	if Comment_Controller.is_some() {
		Extra_Properties.push(ObjectPropertyKind::new_object_property(
			SPAN,
			PropertyKey::new_static_string_literal(
				SPAN,
				Allocator.alloc_str(Comments_Surface),
				None,
				&Builder,
			),
			Identifier(Comments_Function, Allocator),
			false,
			&Builder,
		));
	}

	Out.push(Const_Statement(
		"__WaterSyntheticExtras",
		Object_Expression(Extra_Properties, Allocator),
		Allocator,
	));

	Out.push(Commands_Function(Methods, Allocator));

	Ok(Out)
}

/// Builds the command-registration function with one push per method.
fn Commands_Function<'a>(
	Methods:&[&Method],

	Allocator:&'a Allocator,
) -> Statement<'a> {
	let Builder = AstBuilder::new(Allocator);

	let Empty:oxc_allocator::Vec<'a, ArrayExpressionElement<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	let mut Body:Vec<Statement<'a>> = vec![Const_Statement(
		"Commands",
		Array_Expression(Empty, Allocator),
		Allocator,
	)];

	for Method in Methods {
		let Command = String_Expression(
			&format!("waterProbe.call.{}", Method.Name),
			Allocator,
		);

		let Surface = String_Expression(
			&format!("VSCodeAPI/languages/{}", Method.Name),
			Allocator,
		);

		let Caller = Member(
			Identifier("__WaterSyntheticCalls", Allocator),
			&Method.Name,
			Allocator,
		);

		let Handler = Arrow_Call(
			Identifier("__WaterSyntheticCall", Allocator),
			Arguments_Of(vec![Surface, Caller], Allocator),
			Allocator,
		);

		let Registered = Call_Expression(
			Member(
				Member(Identifier("VSCode", Allocator), "commands", Allocator),
				"registerCommand",
				Allocator,
			),
			Arguments_Of(vec![Command, Handler], Allocator),
			Allocator,
		);

		Body.push(Expression_Statement(
			Call_Expression(
				Member(Identifier("Commands", Allocator), "push", Allocator),
				Arguments_Of(vec![Registered], Allocator),
				Allocator,
			),
			Allocator,
		));
	}

	Body.push(Return_Statement(Identifier("Commands", Allocator), Allocator));

	Function_Declaration("__WaterSyntheticCommands", Body, Allocator)
}

/// Renders the statement list as one CommonJS program through OXC.
fn Render<'a>(
	Statements:Vec<Statement<'a>>,

	Allocator:&'a Allocator,
) -> String {
	let Builder = AstBuilder::new(Allocator);

	let mut Body:oxc_allocator::Vec<'a, Statement<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	for Each in Statements {
		Body.push(Each);
	}

	let Comments:oxc_allocator::Vec<'a, oxc_ast::ast::Comment> =
		oxc_allocator::Vec::new_in(&Builder);

	let Directives:oxc_allocator::Vec<'a, oxc_ast::ast::Directive<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	let Program = Program::new(
		SPAN,
		SourceType::cjs(),
		"",
		Comments,
		None,
		Directives,
		Body,
		&Builder,
	);

	Codegen::new().build(&Program).code
}

/// Parses the assembled synthetic section through the shared OXC parse
/// boundary as CommonJS and refuses diagnostics.
///
/// # Errors
///
/// Returns the joined OXC parse diagnostics.
pub(super) fn Validate(Text:&str) -> Result<(), String> {
	let Allocator = Allocator::default();

	let Parsed = Shared_Parse::Fn(&Allocator, Text, SourceType::cjs());

	let Messages = Shared_Parse::Diagnostics(&Parsed);

	if Messages.is_empty() {
		return Ok(());
	}

	Err(format!(
		"generated synthetic section does not parse: {}",
		Messages.join("; ")
	))
}

/// Builds one identifier expression.
fn Identifier<'a>(Name:&str, Allocator:&'a Allocator) -> Expression<'a> {
	let Builder = AstBuilder::new(Allocator);

	Expression::new_identifier(SPAN, Allocator.alloc_str(Name), &Builder)
}

/// Builds one string literal expression.
fn String_Expression<'a>(Text:&str, Allocator:&'a Allocator) -> Expression<'a> {
	let Builder = AstBuilder::new(Allocator);

	Expression::new_string_literal(
		SPAN,
		Allocator.alloc_str(Text),
		None,
		&Builder,
	)
}

/// Builds one static member expression `Object.Name`.
fn Member<'a>(
	Object:Expression<'a>,

	Name:&str,

	Allocator:&'a Allocator,
) -> Expression<'a> {
	let Builder = AstBuilder::new(Allocator);

	let Property = oxc_ast::ast::IdentifierName::new(
		SPAN,
		Allocator.alloc_str(Name),
		&Builder,
	);

	Expression::new_static_member_expression(
		SPAN, Object, Property, false, &Builder,
	)
}

/// Builds one call expression `Callee(Arguments)`.
fn Call_Expression<'a>(
	Callee:Expression<'a>,

	Arguments:oxc_allocator::Vec<'a, Argument<'a>>,

	Allocator:&'a Allocator,
) -> Expression<'a> {
	let Builder = AstBuilder::new(Allocator);

	Expression::new_call_expression(
		SPAN, Callee, None, Arguments, false, &Builder,
	)
}

/// Builds one array expression from already-built elements.
fn Array_Expression<'a>(
	Elements:oxc_allocator::Vec<'a, ArrayExpressionElement<'a>>,

	Allocator:&'a Allocator,
) -> Expression<'a> {
	let Builder = AstBuilder::new(Allocator);

	Expression::new_array_expression(SPAN, Elements, &Builder)
}

/// Builds one object expression from already-built properties.
fn Object_Expression<'a>(
	Properties:oxc_allocator::Vec<'a, ObjectPropertyKind<'a>>,

	Allocator:&'a Allocator,
) -> Expression<'a> {
	let Builder = AstBuilder::new(Allocator);

	Expression::new_object_expression(SPAN, Properties, &Builder)
}

/// Converts expressions into call arguments.
fn Arguments_Of<'a>(
	Expressions:Vec<Expression<'a>>,

	Allocator:&'a Allocator,
) -> oxc_allocator::Vec<'a, Argument<'a>> {
	let Builder = AstBuilder::new(Allocator);

	let mut Arguments:oxc_allocator::Vec<'a, Argument<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	for Each in Expressions {
		Arguments.push(Argument::from(Each));
	}

	Arguments
}

/// Builds one zero-parameter arrow function with a call expression body.
fn Arrow_Call<'a>(
	Callee:Expression<'a>,

	Arguments:oxc_allocator::Vec<'a, Argument<'a>>,

	Allocator:&'a Allocator,
) -> Expression<'a> {
	let Builder = AstBuilder::new(Allocator);

	let Body = ArrowFunctionBody::new_call_expression(
		SPAN, Callee, None, Arguments, false, &Builder,
	);

	let Params:oxc_allocator::Vec<'a, FormalParameter<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	let Params = FormalParameters::boxed(
		SPAN,
		FormalParameterKind::ArrowFormalParameters,
		Params,
		None,
		&Builder,
	);

	Expression::new_arrow_function_expression(
		SPAN, false, None, Params, None, Body, &Builder,
	)
}

/// Builds one `const Name = Value;` statement.
fn Const_Statement<'a>(
	Name:&str,

	Value:Expression<'a>,

	Allocator:&'a Allocator,
) -> Statement<'a> {
	let Builder = AstBuilder::new(Allocator);

	let Id = BindingPattern::new_binding_identifier(
		SPAN,
		Allocator.alloc_str(Name),
		&Builder,
	);

	let Declarator =
		VariableDeclarator::new(SPAN, Id, None, Some(Value), false, &Builder);

	let mut Declarations:oxc_allocator::Vec<'a, VariableDeclarator<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	Declarations.push(Declarator);

	Statement::new_variable_declaration(
		SPAN,
		VariableDeclarationKind::Const,
		Declarations,
		false,
		&Builder,
	)
}

/// Builds one `function Name() { Body }` declaration.
fn Function_Declaration<'a>(
	Name:&str,

	Statements:Vec<Statement<'a>>,

	Allocator:&'a Allocator,
) -> Statement<'a> {
	let Builder = AstBuilder::new(Allocator);

	let Items:oxc_allocator::Vec<'a, FormalParameter<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	let Params = FormalParameters::boxed(
		SPAN,
		FormalParameterKind::FormalParameter,
		Items,
		None,
		&Builder,
	);

	let mut Body_Statements:oxc_allocator::Vec<'a, Statement<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	for Each in Statements {
		Body_Statements.push(Each);
	}

	let Directives:oxc_allocator::Vec<'a, oxc_ast::ast::Directive<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	let Body = FunctionBody::boxed(SPAN, Directives, Body_Statements, &Builder);

	let Id = BindingIdentifier::new(SPAN, Allocator.alloc_str(Name), &Builder);

	Statement::new_function_declaration(
		SPAN,
		FunctionType::FunctionDeclaration,
		Some(Id),
		false,
		false,
		false,
		None,
		None,
		Params,
		None,
		Some(Body),
		&Builder,
	)
}

/// Builds one `return Value;` statement.
fn Return_Statement<'a>(
	Value:Expression<'a>,

	Allocator:&'a Allocator,
) -> Statement<'a> {
	let Builder = AstBuilder::new(Allocator);

	Statement::new_return_statement(SPAN, Some(Value), &Builder)
}

/// Builds one expression statement.
fn Expression_Statement<'a>(
	Value:Expression<'a>,

	Allocator:&'a Allocator,
) -> Statement<'a> {
	let Builder = AstBuilder::new(Allocator);

	Statement::new_expression_statement(SPAN, Value, &Builder)
}
