//! # Water::Test::CLI::Route::route_promote_flag_parses: route_promote_flag_parses
//!
//! ## Contract
//!
//! - Leaf `Route::route_promote_flag_parses` of `Water::Test::CLI`; the parent
//!   router contract applies.

/// `Route --WaterDir --Promote` parses the explicit promotion flag.
#[test]
fn Fn() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"Route",

		"--WaterDir",

		"WaterDir",

		"--Promote",
	])
	.expect("parse Route --Promote");

	match Parsed.Verb {
		Some(Verb::Enum::Route { WaterDir, Promote }) => {
			assert_eq!(WaterDir, PathBuf::from("WaterDir"));

			assert!(Promote);
		},

		_ => panic!("expected Route"),
	}
}

use std::path::PathBuf;

use clap::{CommandFactory, Parser};

use LibraryWater::CLI::{Root, Verb};
