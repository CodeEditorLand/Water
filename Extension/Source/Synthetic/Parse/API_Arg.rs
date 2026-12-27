//! # LibraryExtension::Synthetic::Parse::API_Arg: sample API argument
//!
//! ## Contract
//!
//! - `Fn(Param, Allocator) -> Argument`: builds the sample argument expression
//!   for one API parameter, falling back to `undefined`.
//!
//! ## Limits
//!
//! - Type matching is substring-based, not a full TypeScript type checker.

/// Builds the sample argument expression for one API parameter.
pub(in crate::Synthetic) fn Fn<'a>(
	Param:&API_Param,

	Allocator:&'a Allocator,
) -> Argument<'a> {
	Argument::from(super::Sample_Type::Fn(&Param.Type, Allocator))
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::Argument;
use Schema::Schema::Shape::API_Param::Struct as API_Param;
