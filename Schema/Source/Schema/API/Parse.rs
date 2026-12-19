//! # Schema::Schema::API::Parse: parse `vscode.d.ts` API functions
//!
//! ## What this is
//!
//! Parses `declare module 'vscode'` with OXC and collects exported functions
//! into sorted `API` entries (namespace, name, params, returns).
//!
//! ## What it refuses
//!
//! - Parse diagnostics or a missing `declare module 'vscode'`: `Err`.

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::{Declaration, Statement};
use oxc_parser::Parser;

use super::Struct;

pub fn Fn(Text:&str, Path:&Path) -> Result<Vec<Struct>, String> {
	let Allocator = Allocator::default();

	let Kind = Rest::Classify::SourceType::Fn(&Path.to_string_lossy());

	let Parsed = Parser::new(&Allocator, Text, Kind).parse();

	super::super::Check_Diagnostics(&Parsed.diagnostics, Path)?;

	let mut Found = false;

	let mut Out:Vec<Struct> = Vec::new();

	for Statement in &Parsed.program.body {
		if let Statement::TSExternalModuleDeclaration(Module) = Statement {
			if Module.id.value.as_str() != Some("vscode") {
				continue;
			}

			Found = true;

			if let Some(Body) = &Module.body {
				super::Module::Fn(Body, Text, &mut Out);
			}
		}
	}

	if !Found {
		return Err(format!(
			"declare module 'vscode' not found in {}",
			Path.display()
		));
	}

	Out.sort_by(|Left, Right| {
		Left.Namespace
			.cmp(&Right.Namespace)
			.then_with(|| Left.Name.cmp(&Right.Name))
	});

	Ok(Out)
}
