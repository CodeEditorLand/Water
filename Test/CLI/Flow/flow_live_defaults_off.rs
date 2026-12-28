//! # Water::Test::CLI::Flow::flow_live_defaults_off: flow_live_defaults_off
//!
//! ## Contract
//!
//! - Leaf `Flow::flow_live_defaults_off` of `Water::Test::CLI`; the parent
//!   router contract applies.

/// `Flow` without `--Live` parses with the default pass cap.
#[test]
fn Fn() {

	let Parsed = Root::Struct::try_parse_from([
		"Water",

		"Flow",

		"--Editor",

		"Editor",

		"--WaterDir",

		"WaterDir",
	])
	.expect("parse Flow");

	match Parsed.Verb {
		Some(Verb::Enum::Flow { MaxPasses, Live, .. }) => {
			assert_eq!(MaxPasses, 8);

			assert!(!Live);
		},

		_ => panic!("expected Flow"),
	}
}

use std::path::PathBuf;

use clap::{CommandFactory, Parser};

use LibraryWater::CLI::{Root, Verb};
