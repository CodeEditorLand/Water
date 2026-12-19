//! # Schema::Schema::API::Module: walk a module block for namespaces
//!
//! ## What this is
//!
//! Collects API functions from the `declare module 'vscode'` block by
//! descending exported and bare namespace declarations.
//!
//! ## What it refuses
//!
//! - Nothing: pure AST walk.

use oxc_ast::ast::{Declaration, Statement, TSModuleBlock};

use super::Struct;

pub fn Fn(Body:&TSModuleBlock<'_>, Text:&str, Out:&mut Vec<Struct>) {
	for Statement in &Body.body {
		match Statement {
			Statement::ExportDeclaration(Export) => {
				match &Export.declaration {
					Declaration::TSNamespaceDeclaration(Namespace) => {
						super::Namespace::Fn(Namespace, Text, Out);
					},

					_ => {},
				}
			},

			Statement::TSNamespaceDeclaration(Namespace) => {
				super::Namespace::Fn(Namespace, Text, Out);
			},

			_ => {},
		}
	}
}
