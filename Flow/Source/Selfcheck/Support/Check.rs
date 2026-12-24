//! # Flow::Selfcheck::Support::Check: Check
//!
//! ## Contract
//!
//!   - `route`: `Coverage::Coverage::Gate::Check::Fn(WaterDir)`; the hard route gate
//!     requires `route/gap == 0` and `unmatched == 0` over the `Coverage.json`
//!     partition (`declared = observed union policySkipped union unobservable
//!     union control union gap`).
//!   - `route_state`: `Flow::RouteState::Check::Fn(WaterDir)` validates the R2P2
//!     ledger (`RouteState.json` or `Target/RouteState.json`), its switch
//!     invariants, corroboration evidence and product boundary.

pub(in crate::Selfcheck) fn Fn(Checks:&mut Vec<Value>, Name:&str, Passed:bool, Detail:&str) {
	Checks.push(json!({ "detail": Detail, "name": Name, "ok": Passed }));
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
use crate::Selfcheck::Support::Determinism::Fn as Determinism;
