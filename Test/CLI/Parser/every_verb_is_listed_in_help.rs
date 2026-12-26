//! # Water::Test::CLI::Parser::every_verb_is_listed_in_help: every_verb_is_listed_in_help
//!
//! ## Contract
//!
//! - Leaf `Parser::every_verb_is_listed_in_help` of `Water::Test::CLI`; the
//!   parent router contract applies.

/// Every verb the enum declares is named in `--help`.
#[test]
fn Fn() {

	let Surface = Root::Struct::command();

	let Listed:Vec<String> = Surface
		.get_subcommands()
		.map(|Each| Each.get_name().to_string())
		.collect();

	for Expected in [
		"Demo",

		"VSCode",

		"Shock",

		"Switch",

		"Drain",

		"Map",

		"Dictionary",

		"SurfaceTable",

		"Emit",

		"Environment",

		"Typecheck",

		"Surface",

		"Schema",

		"Coverage",

		"Route",

		"Corroborate",

		"RouteState",

		"Routes",

		"Reverse",

		"Parity",

		"Flow",

		"Selfcheck",

		"Docs",

		"Node",

		"Harness",

		"NodeBuild",

		"Policy",

		"Oracle",
	] {
		assert!(
			Listed.contains(&String::from(Expected)),

			"`{Expected}` is missing from --help: {Listed:?}"
		);
	}
}

use std::path::PathBuf;

use clap::{CommandFactory, Parser};

use LibraryWater::CLI::{Root, Verb};
