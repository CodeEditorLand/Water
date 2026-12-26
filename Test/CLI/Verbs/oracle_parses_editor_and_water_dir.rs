//! # Water::Test::CLI::Verbs::oracle_parses_editor_and_water_dir: oracle_parses_editor_and_water_dir
//!
//! ## Contract
//!
//! - Leaf `Verbs::oracle_parses_editor_and_water_dir` of `Water::Test::CLI`;
//!   the parent router contract applies.

/// `Oracle --Editor --WaterDir` parses both flags.
#[test]
fn Fn() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"Oracle",

		"--Editor",

		"Editor",

		"--WaterDir",

		"WaterDir",
	])
	.expect("parse Oracle");

	match Parsed.Verb {
		Some(Verb::Enum::Oracle { Editor, WaterDir }) => {
			assert_eq!(Editor, PathBuf::from("Editor"));

			assert_eq!(WaterDir, PathBuf::from("WaterDir"));
		},

		_ => panic!("expected Oracle"),
	}
}

use std::path::PathBuf;

use clap::{CommandFactory, Parser};

use LibraryWater::CLI::{Root, Verb};
