//! # Water::Test::CLI::Verbs::route_state_parses_water_dir: route_state_parses_water_dir
//!
//! ## Contract
//!
//! - Leaf `Verbs::route_state_parses_water_dir` of `Water::Test::CLI`; the
//!   parent router contract applies.

/// `RouteState --WaterDir` parses the water directory flag.
#[test]
fn Fn() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"RouteState",

		"--WaterDir",

		"WaterDir",
	])
	.expect("parse RouteState");

	match Parsed.Verb {
		Some(Verb::Enum::RouteState { WaterDir }) => {
			assert_eq!(WaterDir, PathBuf::from("WaterDir"));
		},

		_ => panic!("expected RouteState"),
	}
}

use std::path::PathBuf;

use clap::{CommandFactory, Parser};

use LibraryWater::CLI::{Root, Verb};
