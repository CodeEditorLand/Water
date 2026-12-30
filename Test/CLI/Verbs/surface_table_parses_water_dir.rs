//! # Water::Test::CLI::Verbs::surface_table_parses_water_dir: surface_table_parses_water_dir
//!
//! ## Contract
//!
//! - Leaf `Verbs::surface_table_parses_water_dir` of `Water::Test::CLI`; the
//!   parent router contract applies.

/// `SurfaceTable --WaterDir` parses the water directory flag.
#[test]
fn Fn() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"SurfaceTable",

		"--WaterDir",

		"WaterDir",
	])
	.expect("parse SurfaceTable");

	match Parsed.Verb {
		Some(Verb::Enum::SurfaceTable { WaterDir }) => {
			assert_eq!(WaterDir, PathBuf::from("WaterDir"));
		},

		_ => panic!("expected SurfaceTable"),
	}
}

use std::path::PathBuf;

use clap::{CommandFactory, Parser};

use LibraryWater::CLI::{Root, Verb};
