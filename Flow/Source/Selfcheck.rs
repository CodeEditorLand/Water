//! # Flow::Selfcheck: gate sweep over a Water directory
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<Value, String>`: runs the gates in fixed order and
//!   writes `<WaterDir>/Selfcheck.json`:
//!   - `coverage`: `Coverage::Coverage::Fn(WaterDir, WaterDir)`.
//!   - `route`: `Coverage::Coverage::Check(WaterDir)`; the hard route gate
//!     requires `route/gap == 0` and `unmatched == 0` over the `Coverage.json`
//!     partition (`declared = observed union policySkipped union unobservable
//!     union control union gap`).
//!   - `route_state`: `Flow::RouteState::Check(WaterDir)` validates the R2P2
//!     ledger (`RouteState.json` or `Target/RouteState.json`), its switch
//!     invariants, corroboration evidence and product boundary.
//!   - `reverse` and `reverse_determinism`: `Reverse::Reverse::Fn` twice,
//!     comparing the raw bytes of `Reverse.json`.
//!   - `parity` and `parity_determinism`: `Parity::Parity::Fn` twice, comparing
//!     the raw bytes of `Parity.json`.
//!   - `naming`: every emitted identifier (reverse stub stems,
//!     `Generated/Water` stems and JSON keys, and exact map rows) must be
//!     present in `Schema.json` or `Dictionary.json`; each `Generated/Water`
//!     map is gated by `Surface::Gate` and the Rust identifier set by
//!     `Core::Surface::Gate_All`.
//!   - `fixture_round_trip`: `Schema::Fixture::Fn` regenerates the two
//!     TypeScript fixtures from `Schema.json`, and `Schema::Schema::Parse::Fn`
//!     reparses them; interfaces and methods must equal the stored model.
//!   - `fixture_determinism`: `Schema::Fixture::Texts` twice must be
//!     byte-identical.
//!   - `policy`: `<WaterDir>/Policy.json` exists.
//!   - `receipts`: `<WaterDir>/receipts/` exists and holds at least one file.
//!   - `tests`: runs `cargo test --no-fail-fast` for every Water workspace
//!     crate from the workspace root, sums the `test result:` pass/fail counts,
//!     and reports them; skips with a passing detail when invoked from a nested
//!     test/selfcheck (`WATER_SELFCHECK_TESTS` set or runtime
//!     `CARGO_MANIFEST_DIR` equal to this crate's manifest directory).
//! - `MUST` record a failing stage as `ok:false` with its error as `detail` and
//!   continue, so every gate is reported; `ok` is true only when every check
//!   passed.
//! - `MUST` preserve the CLI exit contract: `CLI::Run::Fn` returns `Ok` for
//!   `ok:true` (exit 0) and `Err` for `ok:false` (exit 1 via `Binary`).
//! - Refuses an unwritable `<WaterDir>/Selfcheck.json` (mechanism: `Result` via
//!   `Hosted::JSON::Write`).
//!
//! ## Limits
//!
//! - Gate failures are data (`ok:false`), not `Err`; only the final write can
//!   fail.
//! - The `receipts` check does not distinguish a missing directory from an
//!   empty one: both report `receipts/ missing`.
//! - `Schema.json` is expected to be present in a prepared directory, so the
//!   Editor fallback of `Coverage` is never used.
//! - `naming` requires the Reverse stub directory (reverse runs before it) and
//!   treats `Generated/Water` as optional; it validates identifiers and map
//!   rows, not payload strings such as tiles.
//! - `fixture_round_trip` compares interfaces and methods only: the generated
//!   fixture has no `API` section and `Parse::Fn` returns an empty `API`.
//! - Fixture checks use a unique scratch directory under `std::env::temp_dir()`
//!   and remove it before returning.
//! - The `tests` gate discovers Water crates from `cargo metadata --no-deps`
//!   (manifest path under `Element/Water`) and sets `WATER_SELFCHECK_TESTS=1`
//!   on the child `cargo test`, so a test that calls `Selfcheck::Fn` does not
//!   recurse.

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicUsize, Ordering},
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::{Value, json};

/// Monotonic suffix for fixture scratch directories.
static Counter:AtomicUsize = AtomicUsize::new(0);

/// Runs every gate, writes `<WaterDir>/Selfcheck.json`, and returns the
/// written JSON value.
///
/// # Errors
///
/// Returns the write error when `<WaterDir>/Selfcheck.json` cannot be written.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {

	let mut Checks:Vec<Value> = Vec::new();

	// Coverage gate.
	match Coverage::Coverage::Fn(WaterDir, WaterDir) {
		Ok(_) => Check(&mut Checks, "coverage", true, "Coverage.json"),

		Err(Error) => Check(&mut Checks, "coverage", false, &Error),
	}

	// Route gate: probe-first partition, gap == 0 and unmatched == 0.
	match Coverage::Coverage::Check(WaterDir) {
		Ok(Detail) => Check(&mut Checks, "route", true, &Detail),

		Err(Error) => Check(&mut Checks, "route", false, &Error),
	}

	// Route-state gate: validates the R2P2 switch invariants and product
	// boundary before the remaining stages.
	match crate::RouteState::Check(WaterDir) {
		Ok(Detail) => Check(&mut Checks, "route_state", true, &Detail),

		Err(Error) => Check(&mut Checks, "route_state", false, &Error),
	}

	// Reverse gate plus byte determinism across two runs.
	let Reverse = Reverse::Reverse::Fn(WaterDir);

	match Reverse {
		Ok(_) => {
			match Hosted::File::Bytes::Fn(&WaterDir.join("Reverse.json")) {
				Ok(First) => {
					Check(&mut Checks, "reverse", true, "Reverse.json");

					Determinism(
						&mut Checks,

						"reverse_determinism",

						&First,

						Reverse::Reverse::Fn(WaterDir),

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
	let Parity = Parity::Parity::Fn(WaterDir);

	match Parity {
		Ok(_) => {
			match Hosted::File::Bytes::Fn(&WaterDir.join("Parity.json")) {
				Ok(First) => {
					Check(&mut Checks, "parity", true, "Parity.json");

					Determinism(
						&mut Checks,

						"parity_determinism",

						&First,

						Parity::Parity::Fn(WaterDir),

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

/// Naming gate: every emitted identifier is present in the schema symbols or
/// dictionary surfaces, and every exact map row names a declared surface.
fn Naming(WaterDir:&Path) -> Result<String, String> {

	let Model = Core::Input::Schema::Fn(WaterDir)?;

	let Dictionary = Core::Input::Dictionary::Fn(WaterDir)?;

	let mut Emitted:BBTreeSet<String> = BBTreeSet::new();

	let ReverseDir = WaterDir.join(Reverse::Reverse::GENERATED);

	if !ReverseDir.is_dir() {
		return Err(format!("Reverse_Missing: {}", ReverseDir.display()));
	}

	for File in Hosted::Walk::Files::Fn(&ReverseDir, Some("rs")) {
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
		for File in Hosted::Walk::Files::Fn(&Generated, None) {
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
					let Value = Hosted::JSON::Read::Fn(&File)?;

					let Object = Value.as_object().ok_or_else(|| {
						format!("{}: expected a JSON object", File.display())
					})?;

					for Key in Object.keys() {
						if !Key.is_empty() {
							Emitted.insert(Key.clone());
						}
					}

					let Map:BBTreeMap<String, String> =
						serde_json::from_value(Value).map_err(|Error| {
							format!("{}: {Error}", File.display())
						})?;

					Surface::Surface::Gate(
						&Map,

						&Model,

						File.file_stem()
							.and_then(|Item| Item.to_str())
							.unwrap_or(""),
					)?;
				},

				_ => {},
			}
		}
	}

	let MapPath = WaterDir.join("Map").join("Mountain.json");

	let MapValue = Hosted::Map::Read::Fn(&MapPath).map_err(|Error| {
		match &Error {
			Hosted::Map::Error::Enum::Read(_) => {
				format!("Map_Missing: {}", MapPath.display())
			},

			Hosted::Map::Error::Enum::Parse(Message) => {
				format!("{}: {}", MapPath.display(), Message)
			},
		}
	})?;

	let Rows = Hosted::Map::Rows::Fn(&MapValue).ok_or_else(|| {
		format!("{}: missing `files` array", MapPath.display())
	})?;

	let mut Allowed = Core::Surface::Symbols(&Model);

	Allowed.extend(Core::Surface::Declared_All(&Model));

	Allowed.extend(Dictionary.iter().cloned());

	for Row in Hosted::Map::Exact::Fn(Rows) {
		for Key in ["candidate", "surface"] {
			if let Some(Name) = Hosted::Map::Field::Fn(Row, Key) {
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

/// Regenerates the TypeScript fixtures from `Schema.json` and proves they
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
			return Err("fixture round-trip changed schema interfaces or \
			            methods"
				.to_string());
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

/// Runs `cargo test --no-fail-fast` for every Water workspace crate and sums
/// the reported pass/fail counts. Skips when called from a nested test or
/// selfcheck so the gate cannot recurse.
fn Tests() -> Result<String, String> {

	let Manifest = Path::new(env!("CARGO_MANIFEST_DIR"));

	if std::env::var_os("WATER_SELFCHECK_TESTS").is_some()

		|| std::env::var_os("CARGO_MANIFEST_DIR")
			.map(|Dir| Path::new(&Dir) == Manifest)
			.unwrap_or(false)

	{
		return Ok("skipped: nested selfcheck".to_string());
	}

	let Workspace = Canonical(&Manifest.join("..").join("..").join(".."));

	let Metadata = std::process::Command::new("cargo")
		.args(["metadata", "--no-deps", "--format-version", "1"])
		.current_dir(&Workspace)
		.output()
		.map_err(|Error| format!("tests metadata spawn failed: {Error}"))?;

	if !Metadata.status.success() {
		return Err(format!(
			"tests metadata failed: {}",

			Tail(&String::from_utf8_lossy(&Metadata.stderr))
		));
	}

	let Parsed:Value = serde_json::from_slice(&Metadata.stdout)
		.map_err(|Error| format!("tests metadata parse failed: {Error}"))?;

	let WaterRoot = Canonical(&Workspace.join("Element").join("Water"));

	let mut Crates:Vec<String> = Parsed
		.get("packages")
		.and_then(Value::as_array)
		.into_iter()
		.flatten()
		.filter(|Package| {
			Package
				.get("manifest_path")
				.and_then(Value::as_str)
				.map(|Path_Text| Path::new(Path_Text).starts_with(&WaterRoot))
				.unwrap_or(false)
		})
		.filter_map(|Package| {
			Package.get("name").and_then(Value::as_str).map(String::from)
		})
		.collect();

	Crates.sort();

	if Crates.is_empty() {
		return Err("tests refused: no Water crates in workspace".to_string());
	}

	let mut Command = std::process::Command::new("cargo");

	Command.arg("test").arg("--no-fail-fast");

	for Crate in &Crates {
		Command.arg("-p").arg(Crate);
	}

	let Output = Command
		.current_dir(&Workspace)
		.env("WATER_SELFCHECK_TESTS", "1")
		.output()
		.map_err(|Error| format!("tests spawn failed: {Error}"))?;

	let Stdout = String::from_utf8_lossy(&Output.stdout);

	let Stderr = String::from_utf8_lossy(&Output.stderr);

	let (Passed, Failed, Suites) = Counts(&Stdout);

	let Detail =
		format!("{Passed} passed, {Failed} failed across {Suites} suite(s)");

	if Failed > 0 || !Output.status.success() {
		if Failed > 0 {
			return Err(Detail);
		}

		return Err(format!("tests failed to run: {}", Tail(&Stderr)));
	}

	Ok(Detail)
}

/// Sums `test result:` lines into passed, failed and suite counts.
fn Counts(Text:&str) -> (usize, usize, usize) {

	let mut Passed = 0usize;

	let mut Failed = 0usize;

	let mut Suites = 0usize;

	for Line in Text.lines() {
		if !Line.contains("test result:") {
			continue;
		}

		let Tokens:Vec<&str> = Line.split_whitespace().collect();

		let mut Line_Passed = None;

		let mut Line_Failed = None;

		for Pair in Tokens.windows(2) {
			if Pair[1] == "passed;" {
				Line_Passed = Pair[0].parse::<usize>().ok();
			}

			if Pair[1] == "failed;" {
				Line_Failed = Pair[0].parse::<usize>().ok();
			}
		}

		if let (Some(One), Some(Two)) = (Line_Passed, Line_Failed) {
			Passed += One;

			Failed += Two;

			Suites += 1;
		}
	}

	(Passed, Failed, Suites)
}

/// Last few non-empty lines of `Text`, for compact error details.
fn Tail(Text:&str) -> String {

	let mut Lines:Vec<&str> = Text
		.lines()
		.filter(|Line| !Line.trim().is_empty())
		.rev()
		.take(5)
		.collect();

	Lines.reverse();

	Lines.join(" | ")
}

/// Canonicalises `Path` when possible, otherwise keeps it unchanged. On
/// Windows the `\\?\` verbatim prefix is removed so the result matches the
/// plain absolute paths `cargo metadata` reports for the crate filter.
fn Canonical(Path:&Path) -> PathBuf {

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
