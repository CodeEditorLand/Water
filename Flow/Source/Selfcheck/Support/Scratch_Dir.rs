//! # Flow::Selfcheck::Support::Scratch_Dir: Scratch_Dir
//!
//! ## Contract
//!
//! - Leaf `Support::Scratch_Dir` of `Flow::Selfcheck`; the parent router
//!   contract applies.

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
		Tail::Fn as Tail,
	},
	Tests::Fn as Tests,
};
