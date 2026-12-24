//! # Schema::Test::Fixture::Support::Same_Program: Same_Program

//! ## Contract
//!
//! - Leaf `Support::Same_Program` of `Schema::Test::Fixture`; the parent router contract applies.

use std::path::{Path, PathBuf};

use ::Schema::Fixture;

use ::Schema::Schema;

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;

/// Compares two TS sources by parsing both with the same OXC compiler the
/// schema uses and normalizing through `oxc_codegen` (comments and
/// whitespace irrelevant, no hand-rolled stripping).
pub fn Fn(Left:&str, Right:&str) -> bool {
	fn Normalize(Text:&str) -> String {
		let Allocator = oxc_allocator::Allocator::default();

		let Parsed =
			Syntactic::TypeScript::Parse::File::Fn(&Allocator, Text, "fixture.ts");

		oxc_codegen::Codegen::new()
			.with_options(oxc_codegen::CodegenOptions::minify())
			.build(&Parsed.program)
			.code
	}

	Normalize(Left) == Normalize(Right)
}
