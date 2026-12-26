//! # Flow::Selfcheck::Support::Tail: Tail
//!
//! ## Contract
//!
//! - Leaf `Support::Tail` of `Flow::Selfcheck`; the parent router contract
//!   applies.

pub(in crate::Selfcheck) fn Fn(Text:&str) -> String {

	let mut Lines:Vec<&str> = Text
		.lines()
		.filter(|Line| !Line.trim().is_empty())
		.rev()
		.take(5)
		.collect();

	Lines.reverse();

	Lines.join(" | ")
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
		Counts::Fn as Counts,
		Determinism::Fn as Determinism,
		Scratch_Dir::Fn as Scratch_Dir,
	},
	Tests::Fn as Tests,
};
