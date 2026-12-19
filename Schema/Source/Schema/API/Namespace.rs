//! # Schema::Schema::API::Namespace: one namespace declaration
//!
//! ## What this is
//!
//! Reads the namespace name and walks its body for exported API functions.
//!
//! ## What it refuses
//!
//! - Nothing: pure AST walk.

use oxc_ast::ast::TSNamespaceDeclaration;

use super::Struct;

pub fn Fn(
	Namespace:&TSNamespaceDeclaration<'_>,
	Text:&str,
	Out:&mut Vec<Struct>,
) {
	let Name = Namespace.id.name.to_string();

	super::Namespace_Body::Fn(&Name, &Namespace.body, Text, Out);
}
