//! # Flow::Selfcheck::Support::Determinism: Determinism
//!
//! ## Contract
//!
//! - Leaf `Support::Determinism` of `Flow::Selfcheck`; the parent router contract applies.

pub(in crate::Selfcheck) fn Fn(
	Checks:&mut Vec<Value>,

	Name:&str,

	First:&[u8],

	Second:Result<Value, String>,

	Path:&Path,
) {
	match Second {
		Ok(_) => {
			match Hosted::File::Bytes::Fn(Path) {
				Ok(Bytes) if Bytes == First => {
					Check(Checks, Name, true, "byte-identical across two runs");
				},

				Ok(_) => {
					Check(Checks, Name, false, "output changed between runs");
				},

				Err(Error) => {
					Check(Checks, Name, false, &Error);
				},
			}
		},

		Err(Error) => {
			Check(Checks, Name, false, &Error);
		},
	}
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
use crate::Selfcheck::Gates::Fixture_Determinism::Fn as Fixture_Determinism;
use crate::Selfcheck::Tests::Fn as Tests;
use crate::Selfcheck::Support::Counts::Fn as Counts;
use crate::Selfcheck::Support::Tail::Fn as Tail;
use crate::Selfcheck::Support::Canonical::Fn as Canonical;
use crate::Selfcheck::Support::Scratch_Dir::Fn as Scratch_Dir;
use crate::Selfcheck::Support::Check::Fn as Check;
