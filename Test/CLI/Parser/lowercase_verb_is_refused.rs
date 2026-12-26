//! # Water::Test::CLI::Parser::lowercase_verb_is_refused: lowercase_verb_is_refused
//!
//! ## Contract
//!
//! - Leaf `Parser::lowercase_verb_is_refused` of `Water::Test::CLI`; the parent
//!   router contract applies.

/// A lowercase verb spelling is refused by the parser.
#[test]
fn Fn() {

	assert!(
		Root::Struct::try_parse_from([
			"Water",

			"flow",

			"--Editor",

			"Editor",

			"--WaterDir",

			"WaterDir",
		])
		.is_err(),

		"a lowercase verb must not parse"
	);
}

use std::path::PathBuf;

use clap::{CommandFactory, Parser};

use LibraryWater::CLI::{Root, Verb};
