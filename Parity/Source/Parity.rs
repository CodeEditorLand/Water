//! # Parity::Parity: replay parity classification and receipts
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<Value, String>`: replays the recorded harness
//!   events against the declared surface set, writes `<WaterDir>/Parity.json`,
//!   writes the recorded replay as `<WaterDir>/Replay.json`, writes a
//!   deterministic receipt under `<WaterDir>/receipts/Parity.json`, and returns
//!   the written parity JSON value.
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
//!   dictionary surfaces, via `Core::Surface::Normalize_Preferred`), with the
//!   Coverage canonical-port mapping as fallback for observed gRPC ports
//!   (`ExtHostRPC/<numeric id>/$method` -> `ExtHostRPC/<proxyOrder[Index]>`,
//!   `ExtHostRPC/MainThread<X>/$method` -> `ExtHostRPC/MainThread<X>Shape`,
//!   `ExtHostRPC/<context>/$method` -> the single shape declaring `$method`,
//!   via `Coverage::Coverage::{Canonical_Port, Canonical_Port_By_Method}` and
//!   `Protocol.json` `proxyOrder`/`shapeMethods`): `unexercised` when no event
//!   was recorded, `observed` when at least one was, and `match` / `expected` /
//!   `mismatch` through `Classify::Fn` - a real mismatch is any event with
//!   `Error: true` whose `Flow` is not an expected failure (`fuzz/fail`,
//!   `ui/fail`, `synthetic/fail`, or any `Flow` containing `/fail`), or
//!   duplicate call records for the same surface and `ArgsBytes` that disagree
//!   on `ResultBytes`; a surface with no real mismatch but at least one
//!   expected failure is `expected`.
//! - `MUST` emit `<WaterDir>/Parity.json` as `{aliases:[], candidate,
//!   counts:{declared,aliases,fields,observed,
//!   unexercised,match,expected,mismatch}, expected:[], feasible, independent,
//!   match:[], mismatch:[], proven, reference, status, unexercised:[]}` with
//!   every list sorted and unique and no `replay` block; `reference` names the
//!   pinned VS Code reference, `candidate` names the emitted Rust candidate,
//!   `independent` and `feasible` record whether an independent comparison was
//!   performed, `proven` is `independent && feasible`, and `status` is `Proven`
//!   only when proven, else `Not_Proven`. The receipt is `{candidate, counts,
//!   digests, feasible, independent, proven, reference, status}` where
//!   `digests` maps each present input (Schema.json, Dictionary.json,
//!   Map/Mountain.json or maps/Mountain.json, the events file, Policy.json,
//!   Reverse.json, Coverage.json) to its lowercase SHA-256 hex digest; no
//!   timestamps, so two runs are byte-identical.
//! - `MUST` call `Replay::Fn` to replay the bounded `Args` samples against the
//!   generated contract handlers and write its `{basis, classes, counts,
//!   diffs}` value as `<WaterDir>/Replay.json`, separate from `Parity.json` and
//!   the receipt, and call `Shortcuts::Fn` to write `<WaterDir>/Shortcuts.json`
//!   with the recorded-deterministic `Native` proposals.
//! - `MUST` read the events from `<WaterDir>/Harness/Events.json` when present,
//!   else `<WaterDir>/Events.json`, accepting the drained shape (`{events,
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

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::{Value, json};

use Schema::Schema::Model;

#[path = "Parity/Classification.rs"]
pub mod Classification;

#[path = "Parity/Classify.rs"]
pub mod Classify;

#[path = "Parity/CrossProcess.rs"]
pub mod CrossProcess;

#[path = "Parity/Differential.rs"]
pub mod Differential;

#[path = "Parity/Expected_Flow.rs"]
pub mod Expected_Flow;

#[path = "Parity/Oracle.rs"]
pub mod Oracle;

#[path = "Parity/Record.rs"]
pub mod Record;

#[path = "Parity/Replay.rs"]
pub mod Replay;

#[path = "Parity/Shortcuts.rs"]
pub mod Shortcuts;

#[path = "Parity/UI.rs"]
pub mod UI;

/// Reverse artifact directory relative to `WaterDir`.
pub const GENERATED:&str = "Reverse/Mountain/Generated";

/// Receipt file relative to `WaterDir`.
pub const RECEIPT:&str = "receipts/Parity.json";

/// Recorded replay file relative to `WaterDir`.
pub const REPLAY:&str = "Replay.json";

/// Comparison reference name recorded in `Parity.json`.
pub const REFERENCE:&str = "pinned VS Code";

/// Comparison candidate name recorded in `Parity.json`.
pub const CANDIDATE:&str = "emitted Rust";

/// Runs the parity pass, writes `<WaterDir>/Parity.json`,
/// `<WaterDir>/Replay.json` and the receipt, and returns the written parity
/// JSON value.
///
/// # Errors
///
/// Returns `Schema_Missing`, `Dictionary_Missing`, `Events_Missing`,
/// `Reverse_Missing`, `Reverse_Stub_Invalid` or `Reverse_Stub_Missing`, a
/// path-prefixed parse error for malformed input JSON, a path-prefixed error
/// for an event row without a non-empty string `Port`, and the write error
/// when either output cannot be written.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {

	let SchemaPath = WaterDir.join("Schema.json");

	if !SchemaPath.is_file() {
		return Err(format!("Schema_Missing: {}", SchemaPath.display()));
	}

	let Model = Core::Input::Schema::Fn(WaterDir)?;

	let Dictionary = Core::Input::Dictionary::Fn(WaterDir)?;

	// Schema callable methods union distinct dictionary surfaces are declared
	// parity surfaces. Dictionary surfaces whose final `/` segment names a
	// schema callable method are aliases of that method, not separate declared
	// surfaces. Interface fields are registry slots, excluded from declared
	// and counted separately.
	let Schema = Core::Surface::Callable(&Model);

	let Aliases = Core::Surface::Aliases(&Model, &Dictionary);

	let Dictionary_Distinct:BBTreeSet<String> = Dictionary
		.iter()
		.filter(|Name| !Aliases.contains(*Name))
		.cloned()
		.collect();

	let Declared = Core::Surface::Union(&Schema, &Dictionary_Distinct);

	let Fields:BBTreeSet<String> =
		Core::Surface::Fields(&Model).difference(&Declared).cloned().collect();

	let Allowed = Core::Surface::Union_Declared(&Model, &Dictionary);

	Load_Stubs(WaterDir, &Model, &Allowed)?;

	let EventsPath = Core::Input::Events::Fn(WaterDir)?;

	let Shape_Of = Coverage::Coverage::Shape_Of_Method(WaterDir);

	let Proxy_Order = Coverage::Coverage::Proxy_Order_Of(WaterDir);

	let Events = Load_Events(
		&EventsPath,

		&Shape_Of,

		&Proxy_Order,

		&Schema,

		&Dictionary,
	)?;

	let Observed:BBTreeSet<String> = Events.keys().cloned().collect();

	let Unexercised:BBTreeSet<String> = Declared
		.iter()
		.filter(|Item| !Observed.contains(*Item))
		.cloned()
		.collect();

	let mut Match:BBTreeSet<String> = BBTreeSet::new();

	let mut Expected:BBTreeSet<String> = BBTreeSet::new();

	let mut Mismatch:BBTreeSet<String> = BBTreeSet::new();

	for Surface in Observed.iter() {
		let Records =
			Events.get(Surface).map(|Items| Items.as_slice()).unwrap_or(&[]);

		match Classify::Fn_For(Surface, Records) {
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

	Hosted::JSON::Write::Fn(&WaterDir.join(REPLAY), &Replay)?;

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

	// No independent upstream-vs-candidate comparison is performed here: the
	// recorded rows are checked against each other and replay round-trips
	// samples generated from the same events, so behavioural parity stays
	// unproven until an independent comparison exists.
	let Comparison =
		Hosted::Comparison::Pair(REFERENCE, CANDIDATE, false, false);

	let mut Value = json!({
		"aliases": Aliases.iter().collect::<Vec<&String>>(),
		"counts": Counts.clone(),
		"expected": Expected.iter().collect::<Vec<&String>>(),
		"match": Match.iter().collect::<Vec<&String>>(),
		"mismatch": Mismatch.iter().collect::<Vec<&String>>(),
		"unexercised": Unexercised.iter().collect::<Vec<&String>>(),
	});

	Merge(&mut Value, &Comparison);

	Hosted::JSON::Write::Fn(&WaterDir.join("Parity.json"), &Value)?;

	let mut Receipt = json!({
		"counts": Counts,
		"digests": Digests_Of(WaterDir, &EventsPath)?,
	});

	Merge(&mut Receipt, &Comparison);

	Hosted::JSON::Write::Fn(&WaterDir.join(RECEIPT), &Receipt)?;

	Differential::Fn(WaterDir, &Counts)?;

	UI::Fn(WaterDir)?;

	CrossProcess::Fn(WaterDir)?;

	Ok(Value)
}

/// Reads and validates the Reverse stubs: every schema-declared surface
/// (including interface fields, which still get stubs) has a stub, each stub's
/// `SURFACE` const matches its file stem and names a schema or dictionary
/// surface.
fn Load_Stubs(
	WaterDir:&Path,

	Model:&Model,

	Allowed:&BBTreeSet<String>,
) -> Result<BBTreeSet<String>, String> {

	let Dir = WaterDir.join(GENERATED);

	if !Dir.is_dir() {
		return Err(format!("Reverse_Missing: {}", Dir.display()));
	}

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	for File in Hosted::Walk::Files::Fn(&Dir, Some("rs")) {
		let Name =
			File.file_name().and_then(|Item| Item.to_str()).unwrap_or("");

		if Name == "Module.rs" || Name == "Matrix.rs" {
			continue;
		}

		let Stem =
			File.file_stem().and_then(|Item| Item.to_str()).unwrap_or("");

		let Text = Hosted::File::Read::Fn(&File)
			.map_err(|Error| format!("{}: {}", File.display(), Error))?;

		let Surface =
			Hosted::Code::Const::Fn(&Text, "SURFACE").ok_or_else(|| {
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

/// Normalizes one observed port: exact schema/dictionary match first, then the
/// Coverage canonical-port mapping for runtime gRPC ports.
fn Normalize_Event_Port(
	Port:&str,

	Schema:&BBTreeSet<String>,

	Dictionary:&BBTreeSet<String>,

	Shape_Of:&BBTreeMap<String, Vec<String>>,

	Proxy_Order:&[String],
) -> Option<String> {

	if let Some(Name) =
		Core::Surface::Normalize_Preferred(Port, Schema, Dictionary)

	{
		return Some(Name);
	}

	for Canonical in [
		Coverage::Coverage::Canonical_Port(Port, Shape_Of, Proxy_Order),

		Coverage::Coverage::Canonical_Port_By_Method(Port, Shape_Of),
	]
	.into_iter()
	.flatten()

	{
		if let Some(Name) =
			Core::Surface::Normalize_Preferred(&Canonical, Schema, Dictionary)

		{
			return Some(Name);
		}

		if Schema.contains(&Canonical) || Dictionary.contains(&Canonical) {
			return Some(Canonical);
		}
	}

	None
}

/// Normalizes every event row's `Port` schema-first against schema methods and
/// dictionary surfaces (with the Coverage canonical-port fallback) and groups
/// the call records by surface. Rows with an unknown port (including excluded
/// interface fields) are not declared surfaces and are skipped; rows without a
/// non-empty string `Port` refuse.
fn Load_Events(
	Path:&Path,

	Shape_Of:&BBTreeMap<String, Vec<String>>,

	Proxy_Order:&[String],

	Schema:&BBTreeSet<String>,

	Dictionary:&BBTreeSet<String>,
) -> Result<BBTreeMap<String, Vec<Record::Struct>>, String> {

	let Text = Hosted::File::Read::Fn(Path)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Value = Hosted::JSON::Parse::Fn(&Text)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Rows = Core::Input::Rows::Fn(Path, &Value)?;

	let mut Out:BBTreeMap<String, Vec<Record::Struct>> = BBTreeMap::new();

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

		let Some(Surface) = Normalize_Event_Port(
			Port,

			Schema,

			Dictionary,

			Shape_Of,

			Proxy_Order,
		) else {
			continue;
		};

		let Parsed =
			::Events::Row::Struct::From_Value(Row).map_err(|Error| {
				format!("{}: event {}: {}", Path.display(), Index, Error)
			})?;

		let Record = Record::Struct {
			ArgsBytes:Parsed.ArgsBytes,

			ResultBytes:Parsed.ResultBytes,

			Error:Parsed.Error,

			Flow:Parsed.Flow,

			Args:Parsed.Args,

			Result:Parsed.Result,
		};

		Out.entry(Surface).or_default().push(Record);
	}

	Ok(Out)
}

/// Merges the top-level object fields of `Fields` into `Target`.
fn Merge(Target:&mut Value, Fields:&Value) {

	if let (Some(Object), Some(Source)) =
		(Target.as_object_mut(), Fields.as_object())

	{
		Object.extend(Source.clone());
	}
}

/// Digests of the present inputs: schema, dictionary, optional map/reverse/
/// coverage ledgers, and the resolved events file.
fn Digests_Of(WaterDir:&Path, Events:&Path) -> Result<Value, String> {

	let mut Digests:BBTreeMap<String, String> = BBTreeMap::new();

	for Name in ["Schema.json", "Dictionary.json"] {
		Digests.insert(
			Name.to_string(),

			Hosted::Digest::File(&WaterDir.join(Name))?,
		);
	}

	for Name in [
		"Map/Mountain.json",

		"maps/Mountain.json",

		"Policy.json",

		"Reverse.json",

		"Coverage.json",
	] {
		let Path = WaterDir.join(Name);

		if Path.is_file() {
			Digests.insert(Name.to_string(), Hosted::Digest::File(&Path)?);
		}
	}

	let Relative = Events
		.strip_prefix(WaterDir)
		.map(|Item| Item.to_string_lossy().replace('\\', "/"))
		.unwrap_or_else(|_| Events.to_string_lossy().to_string());

	Digests.insert(Relative, Hosted::Digest::File(Events)?);

	serde_json::to_value(Digests).map_err(|Error| Error.to_string())
}
