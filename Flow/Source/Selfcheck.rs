//! # WaterFlow::Selfcheck: gate sweep over a Water directory
//!
//! ## What this is
//!
//! `Fn(WaterDir)` runs the gates and writes `<WaterDir>/selfcheck.json`:
//!
//! - `coverage`: runs `WaterCoverage::Coverage::Fn(WaterDir, WaterDir)`
//!   (`schema.json` is present in a prepared directory, so the Editor fallback
//!   is never used).
//! - `reverse` and `reverse_determinism`: runs `WaterReverse::Reverse::Fn`
//!   twice and compares the raw bytes of `reverse.json`.
//! - `parity` and `parity_determinism`: runs `WaterParity::Parity::Fn` twice
//!   and compares the raw bytes of `parity.json`.
//! - `policy`: checks `<WaterDir>/policy.json` exists.
//! - `receipts`: checks `<WaterDir>/receipts/` exists and holds at least one
//!   file.
//!
//! Output `{checks:[{name,ok,detail}], ok}` in fixed check order; `ok` is true
//! only when every check passed. A failing stage is recorded as `ok:false`
//! with its error as `detail`; the sweep continues so every gate is reported.
//!
//! ## What it refuses
//!
//! - Writing `selfcheck.json` when the directory is unwritable: `Err`.
//! - Nothing else: gate failures are data (`ok:false`), not `Err`.

use std::path::Path;

use serde_json::{Value, json};

/// Runs every gate, writes `<WaterDir>/selfcheck.json`, and returns the
/// written JSON value.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {
	let mut Checks:Vec<Value> = Vec::new();

	// Coverage gate.
	match WaterCoverage::Coverage::Fn(WaterDir, WaterDir) {
		Ok(_) => Check(&mut Checks, "coverage", true, "coverage.json"),

		Err(Error) => Check(&mut Checks, "coverage", false, &Error),
	}

	// Reverse gate plus byte determinism across two runs.
	let Reverse = WaterReverse::Reverse::Fn(WaterDir);

	match Reverse {
		Ok(_) => {
			match Hosted::File::Bytes(&WaterDir.join("reverse.json")) {
				Ok(First) => {
					Check(&mut Checks, "reverse", true, "reverse.json");

					Determinism(
						&mut Checks,
						"reverse_determinism",
						&First,
						WaterReverse::Reverse::Fn(WaterDir),
						&WaterDir.join("reverse.json"),
					);
				},

				Err(Error) => {
					Check(&mut Checks, "reverse", false, &Error);

					Check(
						&mut Checks,
						"reverse_determinism",
						false,
						"reverse.json unreadable",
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
	let Parity = WaterParity::Parity::Fn(WaterDir);

	match Parity {
		Ok(_) => {
			match Hosted::File::Bytes(&WaterDir.join("parity.json")) {
				Ok(First) => {
					Check(&mut Checks, "parity", true, "parity.json");

					Determinism(
						&mut Checks,
						"parity_determinism",
						&First,
						WaterParity::Parity::Fn(WaterDir),
						&WaterDir.join("parity.json"),
					);
				},

				Err(Error) => {
					Check(&mut Checks, "parity", false, &Error);

					Check(
						&mut Checks,
						"parity_determinism",
						false,
						"parity.json unreadable",
					);
				},
			}
		},

		Err(Error) => {
			Check(&mut Checks, "parity", false, &Error);

			Check(&mut Checks, "parity_determinism", false, &Error);
		},
	}

	// Policy presence gate.
	let Policy = WaterDir.join("policy.json");

	if Policy.is_file() {
		Check(&mut Checks, "policy", true, "policy.json present");
	} else {
		Check(&mut Checks, "policy", false, "policy.json missing");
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

	let Passed = Checks
		.iter()
		.all(|Item| Item.get("ok").and_then(Value::as_bool).unwrap_or(false));

	let Value = json!({ "checks": Checks, "ok": Passed });

	Hosted::JSON::Write(&WaterDir.join("selfcheck.json"), &Value)?;

	Ok(Value)
}

/// Appends one check record.
fn Check(Checks:&mut Vec<Value>, Name:&str, Passed:bool, Detail:&str) {
	Checks.push(json!({ "detail": Detail, "name": Name, "ok": Passed }));
}

/// Compares a second run's output file bytes with the first run's bytes and
/// records the determinism check.
fn Determinism(
	Checks:&mut Vec<Value>,

	Name:&str,

	First:&[u8],

	Second:Result<Value, String>,

	Path:&Path,
) {
	match Second {
		Ok(_) => {
			match Hosted::File::Bytes(Path) {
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
