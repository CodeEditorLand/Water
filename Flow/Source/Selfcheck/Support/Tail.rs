//! # Flow::Selfcheck::Support::Tail: Tail
//!
//! ## Contract
//!
//! - Leaf `Support::Tail` of `Flow::Selfcheck`; the parent router contract applies.

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicUsize, Ordering},
};
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};
use crate::Selfcheck::Counter::Const as Counter;
use crate::Selfcheck::Gates::Naming::Fn as Naming;
use crate::Selfcheck::Gates::Fixture_Round_Trip::Fn as Fixture_Round_Trip;
use crate::Selfcheck::Gates::Fixture_Determinism::Fn as Fixture_Determinism;
use crate::Selfcheck::Tests::Fn as Tests;
use crate::Selfcheck::Support::Counts::Fn as Counts;
use crate::Selfcheck::Support::Canonical::Fn as Canonical;
use crate::Selfcheck::Support::Scratch_Dir::Fn as Scratch_Dir;
use crate::Selfcheck::Support::Check::Fn as Check;
use crate::Selfcheck::Support::Determinism::Fn as Determinism;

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
