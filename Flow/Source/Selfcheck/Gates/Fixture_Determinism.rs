//! # Flow::Selfcheck::Gates::Fixture_Determinism: Fixture_Determinism
//!
//! ## Contract
//!
//! - Leaf `Gates::Fixture_Determinism` of `Flow::Selfcheck`; the parent router contract applies.

pub(in crate::Selfcheck) fn Fn(WaterDir:&Path) -> Result<String, String> {
	let Model = Core::Input::Schema::Fn(WaterDir)?;

	let First = Schema::Fixture::Text::Texts::Fn(&Model)?;

	let Second = Schema::Fixture::Text::Texts::Fn(&Model)?;

	if First.len() != Second.len() {
		return Err("fixture file count changed between runs".to_string());
	}

	for ((Name, Left), (Other, Right)) in First.iter().zip(Second.iter()) {
		if Name != Other || Left.as_bytes() != Right.as_bytes() {
			return Err(format!(
				"fixture output changed between runs for {Name}"
			));
		}
	}

	Ok("byte-identical across two runs".to_string())
}

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicUsize, Ordering},
};
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};
use crate::Selfcheck::Counter::Const as Counter;
use crate::Selfcheck::Gates::Naming::Fn as Naming;
use crate::Selfcheck::Gates::Fixture_Round_Trip::Fn as Fixture_Round_Trip;
use crate::Selfcheck::Tests::Fn as Tests;
use crate::Selfcheck::Support::Counts::Fn as Counts;
use crate::Selfcheck::Support::Tail::Fn as Tail;
use crate::Selfcheck::Support::Canonical::Fn as Canonical;
use crate::Selfcheck::Support::Scratch_Dir::Fn as Scratch_Dir;
use crate::Selfcheck::Support::Check::Fn as Check;
use crate::Selfcheck::Support::Determinism::Fn as Determinism;
