//! # Water::Test::CLI::Route::route_parses_water_dir: route_parses_water_dir
//!
//! ## Contract
//!
//! - Leaf `Route::route_parses_water_dir` of `Water::Test::CLI`; the parent
//!   router contract applies.

/// `Route --WaterDir` parses the water directory flag and defaults `--Promote`
/// to false.
#[test]
fn Fn() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"Route",

		"--WaterDir",

		"WaterDir",
	])
	.expect("parse Route");

	match Parsed.Verb {
		Some(Verb::Enum::Route { WaterDir, Promote }) => {
			assert_eq!(WaterDir, PathBuf::from("WaterDir"));

			assert!(!Promote);
		},

		_ => panic!("expected Route"),
	}
}

use std::path::PathBuf;

use clap::{CommandFactory, Parser};

use LibraryWater::CLI::{Root, Verb};
