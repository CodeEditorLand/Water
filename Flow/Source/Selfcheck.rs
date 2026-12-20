//! # Flow::Selfcheck: gate sweep over a Water directory
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<Value, String>`: runs the gates in fixed order and
//!   writes `<WaterDir>/selfcheck.json`:
//!   - `coverage`: `Coverage::Coverage::Fn(WaterDir, WaterDir)`.
//!   - `reverse` and `reverse_determinism`: `Reverse::Reverse::Fn` twice,
//!     comparing the raw bytes of `reverse.json`.
//!   - `parity` and `parity_determinism`: `Parity::Parity::Fn` twice, comparing
//!     the raw bytes of `parity.json`.
//!   - `naming`: every emitted identifier (reverse stub stems, `Generated/Water`
//!     stems and JSON keys, and exact map rows) must be present in
//!     `schema.json` or `dictionary.json`; each `Generated/Water` map is gated
//!     by `Surface::Gate` and the Rust identifier set by
//!     `Core::Surface::Gate_All`.
//!   - `fixture_round_trip`: `Schema::Fixture::Fn` regenerates the two
//!     TypeScript fixtures from `schema.json`, and `Schema::Schema::Parse::Fn`
//!     reparses them; interfaces and methods must equal the stored model.
//!   - `fixture_determinism`: `Schema::Fixture::Texts` twice must be
//!     byte-identical.
//!   - `policy`: `<WaterDir>/policy.json` exists.
//!   - `receipts`: `<WaterDir>/receipts/` exists and holds at least one file.
//! - `MUST` record a failing stage as `ok:false` with its error as `detail` and
//!   continue, so every gate is reported; `ok` is true only when every check
//!   passed.
//! - `MUST` preserve the CLI exit contract: `CLI::Run::Fn` returns `Ok` for
//!   `ok:true` (exit 0) and `Err` for `ok:false` (exit 1 via `Binary`).
//! - Refuses an unwritable `<WaterDir>/selfcheck.json` (mechanism: `Result` via
//!   `Hosted::JSON::Write`).
//!
//! ## Limits
//!
//! - Gate failures are data (`ok:false`), not `Err`; only the final write can
//!   fail.
//! - The `receipts` check does not distinguish a missing directory from an
//!   empty one: both report `receipts/ missing`.
//! - `schema.json` is expected to be present in a prepared directory, so the
//!   Editor fallback of `Coverage` is never used.
//! - `naming` requires the Reverse stub directory (reverse runs before it) and
//!   treats `Generated/Water` as optional; it validates identifiers and map
//!   rows, not payload strings such as tiles.
//! - `fixture_round_trip` compares interfaces and methods only: the generated
//!   fixture has no `API` section and `Parse::Fn` returns an empty `API`.
//! - Fixture checks use a unique scratch directory under `std::env::temp_dir()`
//!   and remove it before returning.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
	sync::atomic::{AtomicUsize, Ordering},
};

use serde_json::{Value, json};

/// Monotonic suffix for fixture scratch directories.
static Counter:AtomicUsize = AtomicUsize::new(0);

/// Runs every gate, writes `<WaterDir>/selfcheck.json`, and returns the
/// written JSON value.
///
/// # Errors
///
/// Returns the write error when `<WaterDir>/selfcheck.json` cannot be written.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {
	let mut Checks:Vec<Value> = Vec::new();

	// Coverage gate.
	match Coverage::Coverage::Fn(WaterDir, WaterDir) {
		Ok(_) => Check(&mut Checks, "coverage", true, "coverage.json"),

		Err(Error) => Check(&mut Checks, "coverage", false, &Error),
	}

	// Reverse gate plus byte determinism across two runs.
	let Reverse = Reverse::Reverse::Fn(WaterDir);

	match Reverse {
		Ok(_) => {
			match Hosted::File::Bytes(&WaterDir.join("reverse.json")) {
				Ok(First) => {
					Check(&mut Checks, "reverse", true, "reverse.json");

					Determinism(
						&mut Checks,
						"reverse_determinism",
						&First,
						Reverse::Reverse::Fn(WaterDir),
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
	let Parity = Parity::Parity::Fn(WaterDir);

	match Parity {
		Ok(_) => {
			match Hosted::File::Bytes(&WaterDir.join("parity.json")) {
				Ok(First) => {
					Check(&mut Checks, "parity", true, "parity.json");

					Determinism(
						&mut Checks,
						"parity_determinism",
						&First,
						Parity::Parity::Fn(WaterDir),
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
		Ok(Detail) => {
			Check(&mut Checks, "fixture_determinism", true, &Detail)
		},

		Err(Error) => {
			Check(&mut Checks, "fixture_determinism", false, &Error)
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

/// Naming gate: every emitted identifier is present in the schema symbols or
/// dictionary surfaces, and every exact map row names a declared surface.
fn Naming(WaterDir:&Path) -> Result<String, String> {
	let Model = Core::Input::Schema::Fn(WaterDir)?;

	let Dictionary = Core::Input::Dictionary::Fn(WaterDir)?;

	let mut Emitted:BTreeSet<String> = BTreeSet::new();

	let ReverseDir = WaterDir.join(Reverse::Reverse::GENERATED);

	if !ReverseDir.is_dir() {
		return Err(format!("Reverse_Missing: {}", ReverseDir.display()));
	}

	for File in Hosted::Walk::Files(&ReverseDir, Some("rs")) {
		let Name =
			File.file_name().and_then(|Item| Item.to_str()).unwrap_or("");

		if Name == "Module.rs" || Name == "Matrix.rs" {
			continue;
		}

		if let Some(Stem) = File.file_stem().and_then(|Item| Item.to_str()) {
			if !Stem.is_empty() {
				Emitted.insert(Stem.to_string());
			}
		}
	}

	let Generated = WaterDir.join("Generated").join("Water");

	if Generated.is_dir() {
		for File in Hosted::Walk::Files(&Generated, None) {
			match File.extension().and_then(|Item| Item.to_str()) {
				Some("rs") => {
					if let Some(Stem) =
						File.file_stem().and_then(|Item| Item.to_str())
					{
						if !Stem.is_empty() {
							Emitted.insert(Stem.to_string());
						}
					}
				},

				Some("json") => {
					let Value = Hosted::JSON::Read(&File)?;

					let Object = Value.as_object().ok_or_else(|| {
						format!("{}: expected a JSON object", File.display())
					})?;

					for Key in Object.keys() {
						if !Key.is_empty() {
							Emitted.insert(Key.clone());
						}
					}

					let Map:BTreeMap<String, String> =
						serde_json::from_value(Value).map_err(|Error| {
							format!("{}: {Error}", File.display())
						})?;

					let Artifact = File
						.file_stem()
						.and_then(|Item| Item.to_str())
						.unwrap_or("");

					Surface::Surface::Gate(&Map, &Model, Artifact)?;
				},

				_ => {},
			}
		}
	}

	let MapPath = WaterDir.join("Map").join("Mountain.json");

	let MapValue =
		Hosted::Map::Read(&MapPath).map_err(|Error| match &Error {
			Hosted::Map::Error::Read(_) => {
				format!("Map_Missing: {}", MapPath.display())
			},

			Hosted::Map::Error::Parse(Message) => {
				format!("{}: {}", MapPath.display(), Message)
			},
		})?;

	let Rows = Hosted::Map::Rows(&MapValue).ok_or_else(|| {
		format!("{}: missing `files` array", MapPath.display())
	})?;

	let mut Allowed = Core::Surface::Symbols(&Model);

	Allowed.extend(Core::Surface::Declared_All(&Model));

	Allowed.extend(Dictionary.iter().cloned());

	for Row in Hosted::Map::Exact(Rows) {
		for Key in ["candidate", "surface"] {
			if let Some(Name) = Hosted::Map::Field(Row, Key) {
				if !Name.is_empty() && !Allowed.contains(Name) {
					return Err(format!(
						"Naming gate refused: map {Key} `{Name}` is not a \
						 schema or dictionary surface"
					));
				}
			}
		}
	}

	Core::Surface::Gate_All(&Emitted, &Model, &Dictionary)?;

	Ok(format!("{} emitted identifier(s) in schema/dictionary", Emitted.len()))
}

/// Regenerates the TypeScript fixtures from `schema.json` and proves they
/// reparse to the same interfaces and methods.
fn Fixture_Round_Trip(WaterDir:&Path) -> Result<String, String> {
	let Model = Core::Input::Schema::Fn(WaterDir)?;

	let Temp = Scratch_Dir("round-trip");

	let Outcome = (|| {
		let Count = Schema::Fixture::Fn(&Model, &Temp)?;

		let Reparsed = Schema::Schema::Parse::Fn(
			&Temp.join("languageFeatures.ts"),
			&Temp.join("extHost.api.impl.ts"),
		)?;

		if Reparsed.Interfaces != Model.Interfaces
			|| Reparsed.Methods != Model.Methods
		{
			return Err(
				"fixture round-trip changed schema interfaces or methods"
					.to_string(),
			);
		}

		Ok(format!("{Count} declaration(s) round-trip"))
	})();

	let _ = std::fs::remove_dir_all(&Temp);

	Outcome
}

/// Generates the TypeScript fixture texts twice and compares their bytes.
fn Fixture_Determinism(WaterDir:&Path) -> Result<String, String> {
	let Model = Core::Input::Schema::Fn(WaterDir)?;

	let First = Schema::Fixture::Texts(&Model)?;

	let Second = Schema::Fixture::Texts(&Model)?;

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

/// Creates a unique scratch path under the system temporary directory; any
/// stale directory at that path is removed first.
fn Scratch_Dir(Name:&str) -> PathBuf {
	let Dir = std::env::temp_dir().join(format!(
		"WaterSelfcheck-{}-{}-{}",
		std::process::id(),
		Name,
		Counter.fetch_add(1, Ordering::SeqCst)
	));

	let _ = std::fs::remove_dir_all(&Dir);

	Dir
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
