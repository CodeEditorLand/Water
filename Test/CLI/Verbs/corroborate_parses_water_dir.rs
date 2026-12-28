//! # Water::Test::CLI::Verbs::corroborate_parses_water_dir: corroborate_parses_water_dir
//!
//! ## Contract
//!
//! - Leaf `Verbs::corroborate_parses_water_dir` of `Water::Test::CLI`; the
//!   parent router contract applies.

/// `Corroborate --WaterDir` parses the water directory flag.
#[test]
fn Fn() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"Corroborate",

		"--WaterDir",

		"WaterDir",
	])
	.expect("parse Corroborate");

	match Parsed.Verb {
		Some(Verb::Enum::Corroborate { WaterDir }) => {
			assert_eq!(WaterDir, PathBuf::from("WaterDir"));
		},

		_ => panic!("expected Corroborate"),
	}
}

use std::path::PathBuf;

use clap::{CommandFactory, Parser};

use LibraryWater::CLI::{Root, Verb};
