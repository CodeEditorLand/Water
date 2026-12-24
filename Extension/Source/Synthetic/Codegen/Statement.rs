//! # LibraryExtension::Synthetic::Codegen::Statement: OXC statement builders
//!
//! ## Contract
//!
//! - Each leaf builds one OXC `Statement` node used by the statement builders.

pub mod Const_Statement;

pub mod Expression_Statement;

pub mod Function_Declaration;

pub mod Return_Statement;
