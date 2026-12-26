//! # Flow::Selfcheck::Support::Check: Check
//!
//! ## Contract
//!
//!   - `route`: `Coverage::Coverage::Gate::Check::Fn(WaterDir)`; the hard route
//!     gate requires `route/gap == 0` and `unmatched == 0` over the
//!     `Coverage.json` partition (`declared = observed union policySkipped
//!     union unobservable union control union gap`).
//!   - `route_state`: `Flow::RouteState::Check::Fn(WaterDir)` validates the
//!     R2P2 ledger (`RouteState.json` or `Target/RouteState.json`), its switch
//!     invariants, corroboration evidence and product boundary.

pub(in crate::Selfcheck) fn Fn(
	Checks:&mut Vec<Value>,

	Name:&str,

	Passed:bool,

	Detail:&str,
) {

	Checks.push(json!({ "detail": Detail, "name": Name, "ok": Passed }));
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
		Counts::Fn as Counts,
		Determinism::Fn as Determinism,
		Scratch_Dir::Fn as Scratch_Dir,
		Tail::Fn as Tail,
	},
	Tests::Fn as Tests,
};
