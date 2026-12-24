//! # LibraryExtension::Synthetic::Codegen::Expression: OXC expression builders
//!
//! ## Contract
//!
//! - Each leaf builds one OXC `Expression` node used by the statement builders.

pub mod Arguments_Of;

pub mod Array_Expression;

pub mod Arrow_Call;

pub mod Call_Expression;

pub mod Identifier;

pub mod Member;

pub mod Object_Expression;

pub mod String_Expression;
