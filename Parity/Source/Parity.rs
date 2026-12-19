//! # WaterParity::Parity: replay parity classification and receipts
//!
//! ## What this is
//!
//! Replays the recorded harness events against the declared surface set and
//! writes `<WaterDir>/parity.json` plus a deterministic receipt under
//! `<WaterDir>/receipts/Parity.json`.
//!
//! Inputs:
//!
//! - `<WaterDir>/schema.json` (typed `WaterSchema::Schema::Model`) and
//!   `<WaterDir>/dictionary.json` (`surfaces`): the declared surface union is
//!   schema callable methods (interface methods and namespace methods) union
//!   distinct dictionary surfaces. A dictionary surface whose final `/` segment
//!   names a schema callable method (for example
//!   `VSCodeAPI/languages/registerHoverProvider` for `registerHoverProvider`)
//!   is an alias of that method, not a separate declared surface: aliases are
//!   excluded from declared/observed/unexercised and reported separately as
//!   `aliases`. Interface fields are registry slots, not callable surfaces:
//!   they are excluded from declared/observed/unexercised and counted
//!   separately as `fields`.
//! - `<WaterDir>/Reverse/Mountain/Generated/*.rs`: the WaterReverse stubs;
//!   every schema-declared surface must have a stub whose `SURFACE` const
//!   matches its file stem, and no stub may name an undeclared surface.
//! - `<WaterDir>/Harness/events.json` (else `<WaterDir>/events.json`): the
//!   recorded events (`{Port, ArgsBytes, ResultBytes, DurationMS, Error, Flow,
//!   Stack, PID}`).
//!
//! Classification, per declared surface, using exact schema-first
//! normalization (verbatim port or final `/` segment, schema symbols before
//! dictionary surfaces, via `WaterReverse::Reverse::Normalize_Preferred`):
//!
//! - `unexercised`: declared surface with no recorded event.
//! - `observed`: declared surface with at least one recorded event.
//! - `match` / `expected` / `mismatch`: observed surfaces. A real mismatch is
//!   any event with `Error: true` whose `Flow` is not an expected failure
//!   (`fuzz/fail`, `ui/fail`, `synthetic/fail`, or any `Flow` containing
//!   `/fail`), or duplicate call records for the same surface and `ArgsBytes`
//!   that disagree on `ResultBytes`. A surface with no real mismatch but at
//!   least one expected failure is `expected` (counted separately, not a
//!   mismatch); otherwise it is `match`.
//!
//! Output `<WaterDir>/parity.json`:
//! `{counts:{declared,aliases,fields,observed,unexercised,match,expected,mismatch},
//! aliases:[], match:[], expected:[], mismatch:[], unexercised:[]}`, every list
//! sorted and unique. Observed ports that normalize to no declared surface (including
//! interface-field names) are not declared surfaces and are left to
//! `WaterReverse`/`WaterCoverage` (`unmatched`).
//!
//! Receipt `<WaterDir>/receipts/Parity.json`: `{counts, digests}` where
//! `digests` maps each present input (schema.json, dictionary.json,
//! maps/Mountain.json, the events file, reverse.json, coverage.json) to its
//! lowercase SHA-256 hex digest. No timestamps: two runs are byte-identical.
//!
//! ## What it refuses
//!
//! - Missing schema (`Schema_Missing`), dictionary (`Dictionary_Missing`),
//!   events (`Events_Missing`) or reverse artifacts (`Reverse_Missing`).
//! - Malformed JSON or a stub whose `SURFACE` const is missing, disagrees with
//!   its file stem, or names an undeclared surface (`Reverse_Stub_Invalid`),
//!   or a schema-declared surface without a stub (`Reverse_Stub_Missing`).
//! - An event row without a non-empty string `Port`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use WaterSchema::Schema::Model;

/// Reverse artifact directory relative to `WaterDir`.
pub const GENERATED:&str = "Reverse/Mountain/Generated";

/// Receipt file relative to `WaterDir`.
pub const RECEIPT:&str = "receipts/Parity.json";

/// One recorded call record reduced to the fields the parity proxy compares.
struct Record {
	ArgsBytes:u64,
	ResultBytes:u64,
	Error:bool,
	Flow:String,
}

/// Outcome of classifying one observed surface.
enum Classification {
	Match,
	Expected,
	Mismatch,
}

/// Runs the parity pass, writes `<WaterDir>/parity.json` and the receipt, and
/// returns the written parity JSON value.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {
	let Model = Load_Schema(WaterDir)?;

	let Dictionary = Load_Dictionary(WaterDir)?;

	// Schema callable methods union distinct dictionary surfaces are declared
	// parity surfaces. Dictionary surfaces whose final `/` segment names a
	// schema callable method are aliases of that method, not separate declared
	// surfaces. Interface fields are registry slots, excluded from declared
	// and counted separately.
	let Schema = Schema_Methods(&Model);

	let Aliases: BTreeSet<String> = Dictionary
		.iter()
		.filter(|Name| Is_Alias(Name, &Schema))
		.cloned()
		.collect();

	let Dictionary_Distinct:BTreeSet<String> = Dictionary
		.iter()
		.filter(|Name| !Aliases.contains(*Name))
		.cloned()
		.collect();

	let Declared: BTreeSet<String> = Schema
		.iter()
		.chain(Dictionary_Distinct.iter())
		.cloned()
		.collect();

	let Fields: BTreeSet<String> = Schema_Fields(&Model)
		.difference(&Declared)
		.cloned()
		.collect();

	let Allowed = WaterReverse::Reverse::Union_Declared(&Model, &Dictionary);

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
		let Records = Events
			.get(Surface)
			.map(|Items| Items.as_slice())
			.unwrap_or(&[]);

		match Classify(Records) {
			Classification::Match => {
				Match.insert(Surface.clone());
			},

			Classification::Expected => {
				Expected.insert(Surface.clone());
			},

			Classification::Mismatch => {
				Mismatch.insert(Surface.clone());
			},
		}
	}

	let Counts = json!({
		"declared": Declared.len(),
		"aliases": Aliases.len(),
		"fields": Fields.len(),
		"observed": Observed.len(),
		"unexercised": Unexercised.len(),
		"match": Match.len(),
		"expected": Expected.len(),
		"mismatch": Mismatch.len(),
	});

	let Value = json!({
		"counts": Counts.clone(),
		"aliases": Aliases.iter().collect::<Vec<&String>>(),
		"match": Match.iter().collect::<Vec<&String>>(),
		"expected": Expected.iter().collect::<Vec<&String>>(),
		"mismatch": Mismatch.iter().collect::<Vec<&String>>(),
		"unexercised": Unexercised.iter().collect::<Vec<&String>>(),
	});

	crate::JSON::Write(&WaterDir.join("parity.json"), &Value)?;

	let Digests = Digests_Of(WaterDir, &EventsPath)?;

	let Receipt = json!({
		"counts": Counts,
		"digests": Digests,
	});

	crate::JSON::Write(&WaterDir.join(RECEIPT), &Receipt)?;

	Ok(Value)
}

/// Classification rule for one observed surface. A real mismatch is any
/// recorded error whose `Flow` is not an expected probe failure, or duplicate
/// call records sharing `ArgsBytes` but disagreeing on `ResultBytes`. A
/// surface with no real mismatch but at least one expected failure is
/// `expected`; otherwise it is `match`.
fn Classify(Records:&[Record]) -> Classification {
	let mut By_Args:BTreeMap<u64, BTreeSet<u64>> = BTreeMap::new();

	let mut Has_Expected = false;

	for Record in Records.iter() {
		if Record.Error {
			if Expected_Flow(&Record.Flow) {
				Has_Expected = true;
			} else {
				return Classification::Mismatch;
			}
		}

		By_Args
			.entry(Record.ArgsBytes)
			.or_default()
			.insert(Record.ResultBytes);
	}

	if By_Args.values().any(|Item| Item.len() > 1) {
		return Classification::Mismatch;
	}

	if Has_Expected {
		Classification::Expected
	} else {
		Classification::Match
	}
}

/// Whether a `Flow` names an expected probe failure: `fuzz/fail`, `ui/fail`,
/// `synthetic/fail`, or any flow containing `/fail`.
fn Expected_Flow(Flow:&str) -> bool {
	Flow.contains("fuzz/fail")
		|| Flow.contains("ui/fail")
		|| Flow.contains("synthetic/fail")
		|| Flow.contains("/fail")
}

/// Schema callable surfaces: interface method names and namespace method
/// names. Interface fields are registry slots, not callable surfaces.
fn Schema_Methods(Model:&Model) -> BTreeSet<String> {
	let mut Out:BTreeSet<String> = BTreeSet::new();

	for Interface in Model.Interfaces.iter() {
		for Method in Interface.Methods.iter() {
			Insert(&mut Out, &Method.Name);
		}
	}

	for Method in Model.Methods.iter() {
		Insert(&mut Out, &Method.Name);
	}

	Out
}

/// Whether a dictionary surface is an alias of a schema callable method: it
/// has a `/` and its final `/`-separated segment names a schema callable
/// method.
fn Is_Alias(Name:&str, Schema:&BTreeSet<String>) -> bool {
	match Name.rsplit_once('/') {
		Some((_, Last)) => Schema.contains(Last),

		None => false,
	}
}

/// Schema interface field names (registry slots excluded from declared).
fn Schema_Fields(Model:&Model) -> BTreeSet<String> {
	let mut Out:BTreeSet<String> = BTreeSet::new();

	for Interface in Model.Interfaces.iter() {
		for Field in Interface.Fields.iter() {
			Insert(&mut Out, &Field.Name);
		}
	}

	Out
}

/// Inserts a non-empty exact name verbatim.
fn Insert(Set:&mut BTreeSet<String>, Name:&str) {
	if !Name.is_empty() {
		Set.insert(Name.to_string());
	}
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

	let Items = Value
		.get("surfaces")
		.and_then(|Item| Item.as_array())
		.ok_or_else(|| format!("{}: missing `surfaces` array", Path.display()))?;

	let mut Out:BTreeSet<String> = BTreeSet::new();

	for Item in Items.iter() {
		let Name = Item.as_str().ok_or_else(|| {
			format!("{}: `surfaces` entry is not a string", Path.display())
		})?;

		if !Name.is_empty() {
			Out.insert(Name.to_string());
		}
	}

	if Out.is_empty() {
		return Err(format!("Dictionary_Missing: {}", Path.display()));
	}

	Ok(Out)
}

/// Reads and validates the WaterReverse stubs: every schema-declared surface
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
		let Name = File.file_name().and_then(|Item| Item.to_str()).unwrap_or("");

		if Name == "Module.rs" || Name == "Matrix.rs" {
			continue;
		}

		let Stem = File.file_stem().and_then(|Item| Item.to_str()).unwrap_or("");

		let Text = crate::File::Read(&File)
			.map_err(|Error| format!("{}: {}", File.display(), Error))?;

		let Surface = crate::Code::Const(&Text, "SURFACE").ok_or_else(|| {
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

	for Surface in WaterReverse::Reverse::Declared(Model) {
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
) -> Result<BTreeMap<String, Vec<Record>>, String> {
	let Text = crate::File::Read(Path)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Value = crate::JSON::Parse(&Text)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Rows = Event_Rows(Path, &Value)?;

	let mut Out:BTreeMap<String, Vec<Record>> = BTreeMap::new();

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
			WaterReverse::Reverse::Normalize_Preferred(Port, Schema, Dictionary)
		else {
			continue;
		};

		let Record = Record {
			ArgsBytes:Row
				.get("ArgsBytes")
				.and_then(|Item| Item.as_u64())
				.unwrap_or(0),

			ResultBytes:Row
				.get("ResultBytes")
				.and_then(|Item| Item.as_u64())
				.unwrap_or(0),

			Error:Row.get("Error").and_then(|Item| Item.as_bool()).unwrap_or(false),

			Flow:Row
				.get("Flow")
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

	for Name in ["maps/Mountain.json", "reverse.json", "coverage.json"] {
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
