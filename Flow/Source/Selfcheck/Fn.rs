//! # Flow::Selfcheck::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `Flow::Selfcheck`; the parent router contract applies.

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
use crate::Selfcheck::Support::Determinism::Fn as Determinism;

pub fn Fn(WaterDir:&Path) -> Result<Value, String> {
	let mut Checks:Vec<Value> = Vec::new();

	// Coverage gate.
	match Coverage::Coverage::Fn(WaterDir, WaterDir) {
		Ok(_) => Check(&mut Checks, "coverage", true, "Coverage.json"),

		Err(Error) => Check(&mut Checks, "coverage", false, &Error),
	}

	// Route gate: probe-first partition, gap == 0 and unmatched == 0.
	match Coverage::Coverage::Gate::Check::Fn(WaterDir) {
		Ok(Detail) => Check(&mut Checks, "route", true, &Detail),

		Err(Error) => Check(&mut Checks, "route", false, &Error),
	}

	// Route-state gate: validates the R2P2 switch invariants and product
	// boundary before the remaining stages.
	match crate::RouteState::Check::Fn(WaterDir) {
		Ok(Detail) => Check(&mut Checks, "route_state", true, &Detail),

		Err(Error) => Check(&mut Checks, "route_state", false, &Error),
	}

	// Reverse gate plus byte determinism across two runs.
	let Reverse = Reverse::Reverse::Fn::Fn(WaterDir);

	match Reverse {
		Ok(_) => {
			match Hosted::File::Bytes::Fn(&WaterDir.join("Reverse.json")) {
				Ok(First) => {
					Check(&mut Checks, "reverse", true, "Reverse.json");

					Determinism(
						&mut Checks,
						"reverse_determinism",
						&First,
						Reverse::Reverse::Fn::Fn(WaterDir),
						&WaterDir.join("Reverse.json"),
					);
				},

				Err(Error) => {
					Check(&mut Checks, "reverse", false, &Error);

					Check(
						&mut Checks,
						"reverse_determinism",
						false,
						"Reverse.json unreadable",
					);
				},
			}
		},

		Err(Error) => {
			Check(&mut Checks, "reverse", false, &Error);

			Check(&mut Checks, "reverse_determinism", false, &Error);
		},
	}

	// Parity gate plus byte determinism across two runs.
	let Parity = Parity::Parity::Fn::Fn::Fn(WaterDir);

	match Parity {
		Ok(_) => {
			match Hosted::File::Bytes::Fn(&WaterDir.join("Parity.json")) {
				Ok(First) => {
					Check(&mut Checks, "parity", true, "Parity.json");

					Determinism(
						&mut Checks,
						"parity_determinism",
						&First,
						Parity::Parity::Fn::Fn::Fn(WaterDir),
						&WaterDir.join("Parity.json"),
					);
				},

				Err(Error) => {
					Check(&mut Checks, "parity", false, &Error);

					Check(
						&mut Checks,
						"parity_determinism",
						false,
						"Parity.json unreadable",
					);
				},
			}
		},

		Err(Error) => {
			Check(&mut Checks, "parity", false, &Error);

			Check(&mut Checks, "parity_determinism", false, &Error);
		},
	}

	// Naming gate over emitted identifiers and exact map rows.
	match Naming(WaterDir) {
		Ok(Detail) => Check(&mut Checks, "naming", true, &Detail),

		Err(Error) => Check(&mut Checks, "naming", false, &Error),
	}

	// Fixture round-trip gate over the stored schema model.
	match Fixture_Round_Trip(WaterDir) {
		Ok(Detail) => Check(&mut Checks, "fixture_round_trip", true, &Detail),

		Err(Error) => Check(&mut Checks, "fixture_round_trip", false, &Error),
	}

	// Fixture byte determinism across two generations.
	match Fixture_Determinism(WaterDir) {
		Ok(Detail) => Check(&mut Checks, "fixture_determinism", true, &Detail),

		Err(Error) => Check(&mut Checks, "fixture_determinism", false, &Error),
	}

	// Policy presence gate.
	let Policy = WaterDir.join("Policy.json");

	if Policy.is_file() {
		Check(&mut Checks, "policy", true, "Policy.json present");
	} else {
		Check(&mut Checks, "policy", false, "Policy.json missing");
	}

	// Receipts presence gate.
	let Receipts = WaterDir.join("receipts");

	let Count = if Receipts.is_dir() {
		std::fs::read_dir(&Receipts)
			.map(|Entries| {
				Entries.flatten().filter(|Item| Item.path().is_file()).count()
			})
			.unwrap_or(0)
	} else {
		0
	};

	if Count > 0 {
		Check(&mut Checks, "receipts", true, &format!("{Count} receipt(s)"));
	} else {
		Check(&mut Checks, "receipts", false, "receipts/ missing");
	}

	// Bounded Water test-suite gate.
	match Tests() {
		Ok(Detail) => Check(&mut Checks, "tests", true, &Detail),

		Err(Error) => Check(&mut Checks, "tests", false, &Error),
	}

	let Passed = Checks
		.iter()
		.all(|Item| Item.get("ok").and_then(Value::as_bool).unwrap_or(false));

	let Value = json!({ "checks": Checks, "ok": Passed });

	Hosted::JSON::Write::Fn(&WaterDir.join("Selfcheck.json"), &Value)?;

	Ok(Value)
}
