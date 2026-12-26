//! # Flow::Selfcheck::Support::Counts: Counts
//!
//! ## Contract
//!
//! - Leaf `Support::Counts` of `Flow::Selfcheck`; the parent router contract
//!   applies.

pub(in crate::Selfcheck) fn Fn(Text:&str) -> (usize, usize, usize) {

	let mut Passed = 0usize;

	let mut Failed = 0usize;

	let mut Suites = 0usize;

	for Line in Text.lines() {
		if !Line.contains("test result:") {
			continue;
		}

		let Tokens:Vec<&str> = Line.split_whitespace().collect();

		let mut Line_Passed = None;

		let mut Line_Failed = None;

		for Pair in Tokens.windows(2) {
			if Pair[1] == "passed;" {
				Line_Passed = Pair[0].parse::<usize>().ok();
			}

			if Pair[1] == "failed;" {
				Line_Failed = Pair[0].parse::<usize>().ok();
			}
		}

		if let (Some(One), Some(Two)) = (Line_Passed, Line_Failed) {
			Passed += One;

			Failed += Two;

			Suites += 1;
		}
	}

	(Passed, Failed, Suites)
}

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicUsize, Ordering},
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::{Value, json};

use crate::Selfcheck::{
	Counter::Const as Counter,
	Gates::{
		Fixture_Determinism::Fn as Fixture_Determinism,
		Fixture_Round_Trip::Fn as Fixture_Round_Trip,
		Naming::Fn as Naming,
	},
	Support::{
		Canonical::Fn as Canonical,
		Check::Fn as Check,
		Determinism::Fn as Determinism,
		Scratch_Dir::Fn as Scratch_Dir,
		Tail::Fn as Tail,
	},
	Tests::Fn as Tests,
};
