//! # Water::Test::CLI::Flow::flow_parses_live_flag: flow_parses_live_flag
//!
//! ## Contract
//!
//! - Leaf `Flow::flow_parses_live_flag` of `Water::Test::CLI`; the parent
//!   router contract applies.

/// `Flow --Live` parses with the default pass cap.
#[test]
fn Fn() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"Flow",

		"--Editor",

		"Editor",

		"--WaterDir",

		"WaterDir",

		"--Live",
	])
	.expect("parse Flow --Live");

	match Parsed.Verb {
		Some(Verb::Enum::Flow { Editor, WaterDir, MaxPasses, Live }) => {
			assert_eq!(Editor, PathBuf::from("Editor"));

			assert_eq!(WaterDir, PathBuf::from("WaterDir"));

			assert_eq!(MaxPasses, 8);

			assert!(Live);
		},

		_ => panic!("expected Flow"),
	}
}

use std::path::PathBuf;

use clap::{CommandFactory, Parser};

use LibraryWater::CLI::{Root, Verb};
