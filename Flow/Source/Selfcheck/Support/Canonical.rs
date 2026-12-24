//! # Flow::Selfcheck::Support::Canonical: Canonical
//!
//! ## Contract
//!
//! - Leaf `Support::Canonical` of `Flow::Selfcheck`; the parent router contract applies.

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
use crate::Selfcheck::Support::Scratch_Dir::Fn as Scratch_Dir;
use crate::Selfcheck::Support::Check::Fn as Check;
use crate::Selfcheck::Support::Determinism::Fn as Determinism;

pub(in crate::Selfcheck) fn Fn(Path:&Path) -> PathBuf {
	let Resolved =
		std::fs::canonicalize(Path).unwrap_or_else(|_| Path.to_path_buf());

	#[cfg(windows)]
	{
		let Text = Resolved.to_string_lossy();

		if let Some(Rest) = Text.strip_prefix(r"\\?\UNC\") {
			return PathBuf::from(format!(r"\\{}", Rest));
		}

		if let Some(Rest) = Text.strip_prefix(r"\\?\") {
			return PathBuf::from(Rest.to_string());
		}
	}

	Resolved
}
