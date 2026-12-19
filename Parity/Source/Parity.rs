//! # Parity::Parity: replay parity classification and receipts
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<Value, String>`: replays the recorded harness
//!   events against the declared surface set, writes `<WaterDir>/parity.json`
//!   and a deterministic receipt under `<WaterDir>/receipts/Parity.json`, and
//!   returns the written parity JSON value.
//! - `MUST` take the declared surface union as schema callable methods
//!   (interface methods and namespace methods) union distinct dictionary
//!   surfaces; a dictionary surface whose final `/` segment names a schema
//!   callable method (for example `VSCodeAPI/languages/registerHoverProvider`
//!   for `registerHoverProvider`) is an alias of that method and is excluded
//!   from declared/observed/unexercised and reported as `aliases`; interface
//!   fields are registry slots, excluded from declared/observed/unexercised and
//!   counted as `fields`.
//! - `MUST` require a Reverse stub under
//!   `<WaterDir>/Reverse/Mountain/Generated` for every schema-declared surface
//!   (including interface fields), with a `SURFACE` const matching its file
//!   stem, and accept no stub naming a surface outside the schema or
//!   dictionary.
//! - `MUST` classify each declared surface using exact schema-first
//!   normalization (verbatim port or final `/` segment, schema symbols before
//!   dictionary surfaces, via `Core::Surface::Normalize_Preferred`):
//!   `unexercised` when no event was recorded, `observed` when at least one
//!   was, and `match` / `expected` / `mismatch` through `Classify::Fn` - a real
//!   mismatch is any event with `Error: true` whose `Flow` is not an expected
//!   failure (`fuzz/fail`, `ui/fail`, `synthetic/fail`, or any `Flow`
//!   containing `/fail`), or duplicate call records for the same surface and
//!   `ArgsBytes` that disagree on `ResultBytes`; a surface with no real
//!   mismatch but at least one expected failure is `expected`.
//! - `MUST` emit `<WaterDir>/parity.json` as
//!   `{counts:{declared,aliases,fields,observed,unexercised,match,expected,
//!   mismatch}, aliases:[], match:[], expected:[], mismatch:[],
//!   unexercised:[], replay:{counts,diffs}}` with every list sorted and
//!   unique, and the receipt as `{counts, digests, replay}` where `digests`
//!   maps each present input (schema.json, dictionary.json, Map/Mountain.json
//!   or maps/Mountain.json, the events file, policy.json, reverse.json,
//!   coverage.json) to its lowercase SHA-256 hex digest; no timestamps, so two
//!   runs are byte-identical.
//! - `MUST` call `Replay::Fn` to replay the bounded `Args` samples against the
//!   generated contract handlers and include its `{counts, diffs}` value as
//!   `replay` in both `parity.json` and the receipt, and call `Shortcuts::Fn`
//!   to write `<WaterDir>/shortcuts.json` with the parity-proven `Native`
//!   proposals.
//! - `MUST` read the events from `<WaterDir>/Harness/events.json` when present,
//!   else `<WaterDir>/events.json`, accepting the drained shape (`{events,
//!   drained, targets}`), a plain array, or `drained[].events`.
//! - `MUST` read each event row's `Port`, `ArgsBytes`, `ResultBytes`, `Error`,
//!   `Flow` and bounded `Args`/`Result` text samples; a missing numeric or
//!   boolean field defaults to 0 / false and a missing `Flow`/`Args`/`Result`
//!   to the empty string; a row whose `Port` normalizes to no schema callable
//!   method or dictionary surface is skipped.
//! - Refuses a missing schema (`Schema_Missing`), dictionary
//!   (`Dictionary_Missing`), events (`Events_Missing`) or reverse artifacts
//!   (`Reverse_Missing`), malformed JSON, a stub whose `SURFACE` const is
//!   missing, disagrees with its file stem or names an undeclared surface
//!   (`Reverse_Stub_Invalid`), a schema-declared surface without a stub
//!   (`Reverse_Stub_Missing`) and an event row without a non-empty string
//!   `Port` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The Reverse stub scan skips `Module.rs` and `Matrix.rs`.
//! - Only the seven event fields named above are read; other recorded fields
//!   (`DurationMS`, `Stack`, `PID`) are ignored.
//! - A row that normalizes to no declared surface is not reported as
//!   `unmatched`; it is left to `Reverse` and `Coverage`.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use serde_json::{Value, json};
use Schema::Schema::Model;

#[path = "Parity/Classification.rs"]
pub mod Classification;

#[path = "Parity/Classify.rs"]
pub mod Classify;

#[path = "Parity/Expected_Flow.rs"]
pub mod Expected_Flow;

#[path = "Parity/Record.rs"]
pub mod Record;

#[path = "Parity/Replay.rs"]
pub mod Replay;

#[path = "Parity/Shortcuts.rs"]
pub mod Shortcuts;

/// Reverse artifact directory relative to `WaterDir`.
pub const GENERATED:&str = "Reverse/Mountain/Generated";

/// Receipt file relative to `WaterDir`.
pub const RECEIPT:&str = "receipts/Parity.json";

/// Runs the parity pass, writes `<WaterDir>/parity.json` and the receipt, and
/// returns the written parity JSON value.
///
/// # Errors
///
/// Returns `Schema_Missing`, `Dictionary_Missing`, `Events_Missing`,
/// `Reverse_Missing`, `Reverse_Stub_Invalid` or `Reverse_Stub_Missing`, a
/// path-prefixed parse error for malformed input JSON, a path-prefixed error
/// for an event row without a non-empty string `Port`, and the write error
/// when either output cannot be written.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {
	let Model = Load_Schema(WaterDir)?;

	let Dictionary = Load_Dictionary(WaterDir)?;

	// Schema callable methods union distinct dictionary surfaces are declared
	// parity surfaces. Dictionary surfaces whose final `/` segment names a
	// schema callable method are aliases of that method, not separate declared
	// surfaces. Interface fields are registry slots, excluded from declared
	// and counted separately.
	let Schema = Core::Surface::Callable(&Model);

	let Aliases = Core::Surface::Aliases(&Model, &Dictionary);

	let Dictionary_Distinct:BTreeSet<String> = Dictionary
		.iter()
		.filter(|Name| !Aliases.contains(*Name))
		.cloned()
		.collect();

	let Declared = Core::Surface::Union(&Schema, &Dictionary_Distinct);

	let Fields:BTreeSet<String> =
		Core::Surface::Fields(&Model).difference(&Declared).cloned().collect();

	let Allowed = Core::Surface::Union_Declared(&Model, &Dictionary);

	Load_Stubs(WaterDir, &Model, &Allowed)?;

	let EventsPath = Events_Path(WaterDir)?;

	let Events = Load_Events(&EventsPath, &Schema, &Dictionary)?;

	let Observed:BTreeSet<String> = Events.keys().cloned().collect();

	let Unexercised:BTreeSet<String> = Declared
		.iter()
		.filter(|Item| !Observed.contains(*Item))
		.cloned()
		.collect();

	let mut Match:BTreeSet<String> = BTreeSet::new();

	let mut Expected:BTreeSet<String> = BTreeSet::new();

	let mut Mismatch:BTreeSet<String> = BTreeSet::new();

	for Surface in Observed.iter() {
		let Records =
			Events.get(Surface).map(|Items| Items.as_slice()).unwrap_or(&[]);

		match Classify::Fn(Records) {
			Classification::Enum::Match => {
				Match.insert(Surface.clone());
			},

			Classification::Enum::Expected => {
				Expected.insert(Surface.clone());
			},

			Classification::Enum::Mismatch => {
				Mismatch.insert(Surface.clone());
			},
		}
	}

	let Replay = Replay::Fn(WaterDir, &Events)?;

	Shortcuts::Fn(WaterDir, &Events)?;

	let Counts = json!({
		"aliases": Aliases.len(),
		"declared": Declared.len(),
		"expected": Expected.len(),
		"fields": Fields.len(),
		"match": Match.len(),
		"mismatch": Mismatch.len(),
		"observed": Observed.len(),
		"unexercised": Unexercised.len(),
	});

	let Value = json!({
		"aliases": Aliases.iter().collect::<Vec<&String>>(),
		"counts": Counts.clone(),
		"expected": Expected.iter().collect::<Vec<&String>>(),
		"match": Match.iter().collect::<Vec<&String>>(),
		"mismatch": Mismatch.iter().collect::<Vec<&String>>(),
		"replay": Replay.clone(),
		"unexercised": Unexercised.iter().collect::<Vec<&String>>(),
	});

	crate::JSON::Write(&WaterDir.join("parity.json"), &Value)?;

	let Digests = Digests_Of(WaterDir, &EventsPath)?;

	let Receipt = json!({
		"counts": Counts,
		"digests": Digests,
		"replay": Replay,
	});

	crate::JSON::Write(&WaterDir.join(RECEIPT), &Receipt)?;

	Ok(Value)
}

/// Reads `<WaterDir>/schema.json` into the typed schema model.
fn Load_Schema(WaterDir:&Path) -> Result<Model, String> {
	let Path = WaterDir.join("schema.json");

	if !Path.is_file() {
		return Err(format!("Schema_Missing: {}", Path.display()));
	}

	let Value = crate::JSON::Read(&Path)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	serde_json::from_value::<Model>(Value)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))
}

/// Reads `<WaterDir>/dictionary.json` `surfaces` into exact deduplicated names.
fn Load_Dictionary(WaterDir:&Path) -> Result<BTreeSet<String>, String> {
	let Path = WaterDir.join("dictionary.json");

	let Text = crate::File::Read(&Path)
		.map_err(|_| format!("Dictionary_Missing: {}", Path.display()))?;

	let Value = crate::JSON::Parse(&Text)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Out = Core::Surface::Dictionary_Checked(&Value)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	if Out.is_empty() {
		return Err(format!("Dictionary_Missing: {}", Path.display()));
	}

	Ok(Out)
}

/// Reads and validates the Reverse stubs: every schema-declared surface
/// (including interface fields, which still get stubs) has a stub, each stub's
/// `SURFACE` const matches its file stem and names a schema or dictionary
/// surface.
fn Load_Stubs(
	WaterDir:&Path,

	Model:&Model,

	Allowed:&BTreeSet<String>,
) -> Result<BTreeSet<String>, String> {
	let Dir = WaterDir.join(GENERATED);

	if !Dir.is_dir() {
		return Err(format!("Reverse_Missing: {}", Dir.display()));
	}

	let mut Out:BTreeSet<String> = BTreeSet::new();

	for File in crate::Walk::Files(&Dir, Some("rs")) {
		let Name =
			File.file_name().and_then(|Item| Item.to_str()).unwrap_or("");

		if Name == "Module.rs" || Name == "Matrix.rs" {
			continue;
		}

		let Stem =
			File.file_stem().and_then(|Item| Item.to_str()).unwrap_or("");

		let Text = crate::File::Read(&File)
			.map_err(|Error| format!("{}: {}", File.display(), Error))?;

		let Surface =
			crate::Code::Const(&Text, "SURFACE").ok_or_else(|| {
				format!(
					"Reverse_Stub_Invalid: {}: missing string const `SURFACE`",
					File.display()
				)
			})?;

		if Surface != Stem {
			return Err(format!(
				"Reverse_Stub_Invalid: {}: `SURFACE` `{Surface}` != file stem \
				 `{Stem}`",
				File.display()
			));
		}

		if !Allowed.contains(&Surface) {
			return Err(format!(
				"Reverse_Stub_Invalid: {}: surface `{Surface}` is not declared",
				File.display()
			));
		}

		Out.insert(Surface);
	}

	if Out.is_empty() {
		return Err(format!("Reverse_Missing: {}", Dir.display()));
	}

	for Surface in Core::Surface::Declared(Model) {
		if !Out.contains(&Surface) {
			return Err(format!(
				"Reverse_Stub_Missing: {Surface} ({}/{Surface}.rs)",
				Dir.display()
			));
		}
	}

	Ok(Out)
}

/// Resolves the events file: `<WaterDir>/Harness/events.json` when present,
/// else `<WaterDir>/events.json`.
fn Events_Path(WaterDir:&Path) -> Result<PathBuf, String> {
	let Harness = WaterDir.join("Harness").join("events.json");

	if Harness.is_file() {
		return Ok(Harness);
	}

	let Direct = WaterDir.join("events.json");

	if Direct.is_file() {
		return Ok(Direct);
	}

	Err(format!(
		"Events_Missing: {} and {}",
		Harness.display(),
		Direct.display()
	))
}

/// Extracts event rows from the drained shape (`{events, drained, targets}`),
/// a plain array, or `drained[].events` when the flat `events` key is absent.
fn Event_Rows(Path:&Path, Value:&Value) -> Result<Vec<Value>, String> {
	match Value {
		Value::Array(Items) => Ok(Items.clone()),

		Value::Object(Object) => {
			if let Some(Items) = Object
				.get("events")
				.or_else(|| Object.get("Events"))
				.and_then(|Item| Item.as_array())
			{
				return Ok(Items.clone());
			}

			if let Some(Drained) =
				Object.get("drained").and_then(|Item| Item.as_array())
			{
				let mut Out:Vec<Value> = Vec::new();

				for Entry in Drained.iter() {
					if let Some(Items) =
						Entry.get("events").and_then(|Item| Item.as_array())
					{
						Out.extend(Items.iter().cloned());
					}
				}

				return Ok(Out);
			}

			Err(format!("{}: expected an array of events", Path.display()))
		},

		_ => Err(format!("{}: expected an array of events", Path.display())),
	}
}

/// Normalizes every event row's `Port` schema-first against schema methods and
/// dictionary surfaces and groups the call records by surface. Rows with an
/// unknown port (including excluded interface fields) are not declared
/// surfaces and are skipped; rows without a non-empty string `Port` refuse.
fn Load_Events(
	Path:&Path,

	Schema:&BTreeSet<String>,

	Dictionary:&BTreeSet<String>,
) -> Result<BTreeMap<String, Vec<Record::Struct>>, String> {
	let Text = crate::File::Read(Path)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Value = crate::JSON::Parse(&Text)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Rows = Event_Rows(Path, &Value)?;

	let mut Out:BTreeMap<String, Vec<Record::Struct>> = BTreeMap::new();

	for (Index, Row) in Rows.iter().enumerate() {
		let Port = Row.get("Port").and_then(|Item| Item.as_str()).ok_or_else(
			|| {
				format!(
					"{}: event {} missing string `Port`",
					Path.display(),
					Index
				)
			},
		)?;

		if Port.is_empty() {
			return Err(format!(
				"{}: event {} has an empty `Port`",
				Path.display(),
				Index
			));
		}

		let Some(Surface) =
			Core::Surface::Normalize_Preferred(Port, Schema, Dictionary)
		else {
			continue;
		};

		let Record = Record::Struct {
			ArgsBytes:Row
				.get("ArgsBytes")
				.and_then(|Item| Item.as_u64())
				.unwrap_or(0),

			ResultBytes:Row
				.get("ResultBytes")
				.and_then(|Item| Item.as_u64())
				.unwrap_or(0),

			Error:Row
				.get("Error")
				.and_then(|Item| Item.as_bool())
				.unwrap_or(false),

			Flow:Row
				.get("Flow")
				.and_then(|Item| Item.as_str())
				.unwrap_or("")
				.to_string(),

			Args:Row
				.get("Args")
				.and_then(|Item| Item.as_str())
				.unwrap_or("")
				.to_string(),

			Result:Row
				.get("Result")
				.and_then(|Item| Item.as_str())
				.unwrap_or("")
				.to_string(),
		};

		Out.entry(Surface).or_default().push(Record);
	}

	Ok(Out)
}

/// Digests of the present inputs: schema, dictionary, optional map/reverse/
/// coverage ledgers, and the resolved events file.
fn Digests_Of(WaterDir:&Path, Events:&Path) -> Result<Value, String> {
	let mut Digests:BTreeMap<String, String> = BTreeMap::new();

	for Name in ["schema.json", "dictionary.json"] {
		Digests.insert(Name.to_string(), Digest(&WaterDir.join(Name))?);
	}

	for Name in [
		"Map/Mountain.json",
		"maps/Mountain.json",
		"policy.json",
		"reverse.json",
		"coverage.json",
	] {
		let Path = WaterDir.join(Name);

		if Path.is_file() {
			Digests.insert(Name.to_string(), Digest(&Path)?);
		}
	}

	let Relative = Events
		.strip_prefix(WaterDir)
		.map(|Item| Item.to_string_lossy().replace('\\', "/"))
		.unwrap_or_else(|_| Events.to_string_lossy().to_string());

	Digests.insert(Relative, Digest(Events)?);

	serde_json::to_value(Digests).map_err(|Error| Error.to_string())
}

/// Lowercase SHA-256 hex digest of a file's raw bytes.
fn Digest(Path:&Path) -> Result<String, String> {
	let Bytes = crate::File::Bytes(Path)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	use sha2::Digest as _;

	let Hash = sha2::Sha256::digest(&Bytes);

	let mut Out = String::with_capacity(Hash.len() * 2);

	for Byte in Hash.iter() {
		Out.push_str(&format!("{Byte:02x}"));
	}

	Ok(Out)
}
