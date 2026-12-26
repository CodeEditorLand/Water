//! # Water::Test::CLI::Verbs::dictionary_parses_water_dir: dictionary_parses_water_dir
//!
//! ## Contract
//!
//! - Leaf `Verbs::dictionary_parses_water_dir` of `Water::Test::CLI`; the
//!   parent router contract applies.

/// `Dictionary --WaterDir` parses the water directory flag.
#[test]
fn Fn() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"Dictionary",

		"--WaterDir",

		"WaterDir",
	])
	.expect("parse Dictionary");

	match Parsed.Verb {
		Some(Verb::Enum::Dictionary { WaterDir }) => {
			assert_eq!(WaterDir, PathBuf::from("WaterDir"));
		},

		_ => panic!("expected Dictionary"),
	}
}

use std::path::PathBuf;

use clap::{CommandFactory, Parser};

use LibraryWater::CLI::{Root, Verb};
