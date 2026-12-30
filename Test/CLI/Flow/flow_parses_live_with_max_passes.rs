//! # Water::Test::CLI::Flow::flow_parses_live_with_max_passes: flow_parses_live_with_max_passes
//!
//! ## Contract
//!
//! - Leaf `Flow::flow_parses_live_with_max_passes` of `Water::Test::CLI`; the
//!   parent router contract applies.

/// `Flow --MaxPasses 1 --Live` parses both flags together.
#[test]
fn Fn() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"Flow",

		"--Editor",

		"Editor",

		"--WaterDir",

		"WaterDir",

		"--MaxPasses",

		"1",

		"--Live",
	])
	.expect("parse Flow --MaxPasses 1 --Live");

	match Parsed.Verb {
		Some(Verb::Enum::Flow { MaxPasses, Live, .. }) => {
			assert_eq!(MaxPasses, 1);

			assert!(Live);
		},

		_ => panic!("expected Flow"),
	}
}

use std::path::PathBuf;

use clap::{CommandFactory, Parser};

use LibraryWater::CLI::{Root, Verb};
