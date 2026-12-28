//! # LibraryExtension::Test::Synthetic::Support::Assert::Assert_Js_Parses: Assert_Js_Parses

//! ## Contract
//!
//! - Leaf `Support::Assert::Assert_Js_Parses` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Parses generated `extension.js` as CommonJS to prove it is valid JavaScript.
pub fn Fn(Text:&str) {

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,

		Text,

		Syntactic::TypeScript::Oxc::SourceType::cjs(),
	);

	let Errors = Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed);

	assert!(
		Errors.is_empty(),

		"generated extension.js is not valid JavaScript: {}",

		Errors.join("; ")
	);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use LibraryExtension::{Build, Extension as Compiled, Synthetic};

use Schema::Schema::Shape::Model::Struct as Model;
