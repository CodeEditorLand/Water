//! # Flow::Selfcheck::Support::Canonical: Canonical
//!
//! ## Contract
//!
//! - Leaf `Support::Canonical` of `Flow::Selfcheck`; the parent router contract
//!   applies.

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
		Check::Fn as Check,
		Counts::Fn as Counts,
		Determinism::Fn as Determinism,
		Scratch_Dir::Fn as Scratch_Dir,
		Tail::Fn as Tail,
	},
	Tests::Fn as Tests,
};
