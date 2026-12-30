//! # Schema::Test::Fixture::Support::Same_Program: Same_Program

//! ## Contract
//!
//! - Leaf `Support::Same_Program` of `Schema::Test::Fixture`; the parent router
//!   contract applies.

/// Compares two TS sources by parsing both with the same OXC compiler the
/// schema uses and normalizing through `oxc_codegen` (comments and
/// whitespace irrelevant, no hand-rolled stripping).
pub fn Fn(Left:&str, Right:&str) -> bool {

	fn Normalize(Text:&str) -> String {
		let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

		let Parsed = Syntactic::TypeScript::Parse::File::Fn(
			&Allocator,

			Text,

			"fixture.ts",
		);

		Syntactic::TypeScript::Oxc::Codegen::Codegen::new()
			.with_options(
				Syntactic::TypeScript::Oxc::Codegen::CodegenOptions::minify(),
			)
			.build(&Parsed.program)
			.code
	}

	Normalize(Left) == Normalize(Right)
}

use std::path::{Path, PathBuf};

use Schema::{
	Fixture,
	Schema::Shape::{
		Field::Struct as Field,
		Interface::Struct as Interface,
		Method::Struct as Method,
		Method_Param::Struct as Method_Param,
		Model::Struct as Model,
	},
};
