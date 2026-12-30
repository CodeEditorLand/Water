//! # Water::Test::CLI::Verbs::routes_parses_water_dir: routes_parses_water_dir
//!
//! ## Contract
//!
//! - Leaf `Verbs::routes_parses_water_dir` of `Water::Test::CLI`; the parent
//!   router contract applies.

/// `Routes --WaterDir` parses the water directory flag.
#[test]
fn Fn() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"Routes",

		"--WaterDir",

		"WaterDir",
	])
	.expect("parse Routes");

	match Parsed.Verb {
		Some(Verb::Enum::Routes { WaterDir }) => {
			assert_eq!(WaterDir, PathBuf::from("WaterDir"));
		},

		_ => panic!("expected Routes"),
	}
}

use std::path::PathBuf;

use clap::{CommandFactory, Parser};

use LibraryWater::CLI::{Root, Verb};
