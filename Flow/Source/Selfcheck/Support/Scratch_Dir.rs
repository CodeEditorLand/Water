//! # Flow::Selfcheck::Support::Scratch_Dir: Scratch_Dir
//!
//! ## Contract
//!
//! - Leaf `Support::Scratch_Dir` of `Flow::Selfcheck`; the parent router contract applies.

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
use crate::Selfcheck::Support::Tail::Fn as Tail;
use crate::Selfcheck::Support::Canonical::Fn as Canonical;
use crate::Selfcheck::Support::Check::Fn as Check;
use crate::Selfcheck::Support::Determinism::Fn as Determinism;

pub(in crate::Selfcheck) fn Fn(Name:&str) -> PathBuf {
	let Dir = std::env::temp_dir().join(format!(
		"WaterSelfcheck-{}-{}-{}",
		std::process::id(),
		Name,
		Counter.fetch_add(1, Ordering::SeqCst)
	));

	let _ = std::fs::remove_dir_all(&Dir);

	Dir
}
