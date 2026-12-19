//! # WaterSchema::Schema::Namespace_Body: namespace body walk
//!
//! ## What this is
//!
//! Walks a namespace body, descending nested namespaces with dotted names and
//! adding each exported function declaration.
//!
//! ## What it refuses
//!
//! - Nothing: pure AST walk.

use oxc_ast::ast::{
	Declaration, Statement, TSNamespaceDeclarationBody,
};

use super::API;

pub fn Fn(
	Namespace:&str,

	Body:&TSNamespaceDeclarationBody<'_>,

	Text:&str,

	Out:&mut Vec<API>,
) {
	match Body {
		TSNamespaceDeclarationBody::TSModuleBlock(Block) => {
			for Statement in &Block.body {
				if let Statement::ExportDeclaration(Export) = Statement {
					if let Declaration::FunctionDeclaration(Function) =
						&Export.declaration
					{
						super::Add_API::Fn(Namespace, Function, Text, Out);
					}
				}
			}
		},

		TSNamespaceDeclarationBody::TSNamespaceDeclaration(Nested) => {
			let Dotted = format!("{Namespace}.{}", Nested.id.name);

			super::Namespace_Body::Fn(&Dotted, &Nested.body, Text, Out);
		},
	}
}
