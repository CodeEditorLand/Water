//! # Coverage::Coverage: declared/emitted/observed/gap ledger
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path, Editor:&Path) -> Result<Value, String>`: computes the
//!   coverage ledger, writes `<WaterDir>/coverage.json` and returns the written
//!   JSON value.
//! - `MUST` define `declared` as `Core::Surface::Union_Declared_All` (schema
//!   declared surfaces union every dictionary surface), `emitted` as exact
//!   `maps/Mountain.json` row fields (`candidate`/`surface`/`tile`) plus JSON
//!   keys, string values and `.rs` stems under `<WaterDir>/Generated/Water/**`,
//!   and `observed` as normalized ports from `Harness/events.json` else
//!   `events.json`, otherwise tile receipt `Surface` values under `tiles/`.
//! - `MUST` normalize observed ports schema-first: an exact schema symbol or
//!   final `/` segment equal to one, then the same against dictionary surfaces;
//!   unmatched ports stay verbatim in `unmatched`.
//! - `MUST` sort every set (`BTreeSet`) and write deterministic JSON with
//!   `counts`, `declared`, `emitted`, `observed`, `unmatched`,
//!   `observedPresent` and `gap` (`declared - emitted - observed`, plus
//!   `emitted - declared` and `observed - declared`).
//! - `Normalize(Port:&str, Declared:&BTreeSet<String>) -> Option<String>`:
//!   delegates to `Core::Surface::Normalize`.
//! - `Normalize_Preferred(Port, Schema, Dictionary) -> Option<String>`:
//!   delegates to `Core::Surface::Normalize_Preferred`.
//! - Refuses a missing, unreadable or malformed `schema.json`, a missing or
//!   empty `dictionary.json` (`Dictionary_Missing`), or an Editor missing the
//!   two schema TypeScript sources (mechanism: `Result`).
//! - Refuses a missing `maps/Mountain.json` (`Map_Missing`) or a map without a
//!   `files` array (mechanism: `Result`).
//! - Refuses malformed generated JSON, events (missing `Port`) or tile receipts
//!   (missing `Surface`) with the file path (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Normalization is exact-name or final-segment only; no fuzzy or
//!   case-insensitive matching.
//! - `schemaDeclared` is the schema declared set while `dictionaryDeclared`
//!   counts every dictionary surface; `declared` is their union.

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use serde_json::{Value, json};
use Schema::Schema::Model;

/// Computes the coverage ledger, writes `<WaterDir>/coverage.json`, and
/// returns the written JSON value.
pub fn Fn(WaterDir:&Path, Editor:&Path) -> Result<Value, String> {
	let Model = Load_Schema(WaterDir, Editor)?;

	let Schema_Declared = Core::Surface::Declared(&Model);

	let Dictionary = Load_Dictionary(WaterDir)?;

	let Declared = Core::Surface::Union_Declared_All(&Model, &Dictionary);

	let Emitted = Emitted_Of(WaterDir)?;

	let (Observed, Unmatched, Observed_Present) =
		Observed_Of(WaterDir, &Schema_Declared, &Dictionary)?;

	let Schema_Observed:BTreeSet<String> = Observed
		.iter()
		.filter(|Item| Schema_Declared.contains(*Item))
		.cloned()
		.collect();

	let Dictionary_Observed:BTreeSet<String> = Observed
		.iter()
		.filter(|Item| !Schema_Declared.contains(*Item))
		.cloned()
		.collect();

	let Gap_Declared:Vec<String> = Declared
		.iter()
		.filter(|Item| !Emitted.contains(*Item) && !Observed.contains(*Item))
		.cloned()
		.collect();

	let Gap_Emitted:Vec<String> = Emitted
		.iter()
		.filter(|Item| !Declared.contains(*Item))
		.cloned()
		.collect();

	let Gap_Observed:Vec<String> = Observed
		.iter()
		.filter(|Item| !Declared.contains(*Item))
		.cloned()
		.collect();

	let Value = json!({
		"counts": {
			"declared": Declared.len(),
			"dictionaryDeclared": Dictionary.len(),
			"dictionaryObserved": Dictionary_Observed.len(),
			"emitted": Emitted.len(),
			"gap": Gap_Declared.len(),
			"observed": Observed.len(),
			"schemaDeclared": Schema_Declared.len(),
			"schemaObserved": Schema_Observed.len(),
			"unmatched": Unmatched.len(),
		},
		"declared": Declared.iter().collect::<Vec<&String>>(),
		"emitted": Emitted.iter().collect::<Vec<&String>>(),
		"gap": {
			"declared": Gap_Declared,
			"emitted": Gap_Emitted,
			"observed": Gap_Observed,
		},
		"observed": Observed.iter().collect::<Vec<&String>>(),
		"observedPresent": Observed_Present,
		"unmatched": Unmatched.iter().collect::<Vec<&String>>(),
	});

	crate::JSON::Write(&WaterDir.join("coverage.json"), &Value)?;

	Ok(Value)
}

/// Reads `<WaterDir>/schema.json` when present, otherwise parses the Editor's
/// vendored `languageFeatures.ts` and `extHost.api.impl.ts` via `Schema`.
fn Load_Schema(WaterDir:&Path, Editor:&Path) -> Result<Model, String> {
	let SchemaPath = WaterDir.join("schema.json");

	if SchemaPath.is_file() {
		let Value = crate::JSON::Read(&SchemaPath)
			.map_err(|Error| format!("{}: {}", SchemaPath.display(), Error))?;

		return serde_json::from_value::<Model>(Value)
			.map_err(|Error| format!("{}: {}", SchemaPath.display(), Error));
	}

	let (Features, ExtHost) = Editor_Paths(Editor)?;

	Schema::Schema::Parse::Fn(&Features, &ExtHost)
}

/// Resolves the two schema TypeScript sources under an Editor root (repo root
/// with `src/`, or the `src/` directory itself).
fn Editor_Paths(Editor:&Path) -> Result<(PathBuf, PathBuf), String> {
	let Features = Path::new("vs")
		.join("editor")
		.join("common")
		.join("services")
		.join("languageFeatures.ts");

	let ExtHost = Path::new("vs")
		.join("workbench")
		.join("api")
		.join("common")
		.join("extHost.api.impl.ts");

	for Base in [Editor.join("src"), Editor.to_path_buf()] {
		let FeaturesPath = Base.join(&Features);

		let ExtHostPath = Base.join(&ExtHost);

		if FeaturesPath.is_file() && ExtHostPath.is_file() {
			return Ok((FeaturesPath, ExtHostPath));
		}
	}

	Err(format!(
		"schema sources not found under {} (expected \
		 src/vs/editor/common/services/languageFeatures.ts and \
		 src/vs/workbench/api/common/extHost.api.impl.ts)",
		Editor.display()
	))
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

/// Normalizes one observed `Port` 1:1 to an exact declared surface: the whole
/// port when it is declared, otherwise its final `/`-separated segment when
/// that is declared. Returns `None` otherwise (unmatched).
pub fn Normalize(Port:&str, Declared:&BTreeSet<String>) -> Option<String> {
	Core::Surface::Normalize(Port, Declared)
}

/// Normalizes one observed `Port` preferring schema-declared symbols over
/// dictionary-only surfaces: an exact schema symbol or final `/` segment equal
/// to a schema symbol wins, then the same match against dictionary surfaces.
/// Returns `None` otherwise (unmatched).
pub fn Normalize_Preferred(
	Port:&str,

	Schema:&BTreeSet<String>,

	Dictionary:&BTreeSet<String>,
) -> Option<String> {
	Core::Surface::Normalize_Preferred(Port, Schema, Dictionary)
}

/// Emitted surfaces from exact map rows and generated Water artifacts.
fn Emitted_Of(WaterDir:&Path) -> Result<BTreeSet<String>, String> {
	let mut Out:BTreeSet<String> = BTreeSet::new();

	let MapPath = WaterDir.join("maps").join("Mountain.json");

	let MapText = crate::File::Read(&MapPath)
		.map_err(|_| format!("Map_Missing: {}", MapPath.display()))?;

	let Map = crate::JSON::Parse(&MapText)
		.map_err(|Error| format!("{}: {}", MapPath.display(), Error))?;

	let Rows =
		Map.get("files").and_then(|Item| Item.as_array()).ok_or_else(|| {
			format!("{}: missing `files` array", MapPath.display())
		})?;

	for Row in Rows.iter() {
		let Kind =
			Row.get("match").and_then(|Item| Item.as_str()).unwrap_or("none");

		// Fuzzy and none rows are gap rows, not emitted surfaces.
		if Kind != "exact" {
			continue;
		}

		for Key in ["candidate", "surface", "tile"] {
			if let Some(Name) = Row.get(Key).and_then(|Item| Item.as_str()) {
				Insert(&mut Out, Name);
			}
		}
	}

	let Generated = WaterDir.join("Generated").join("Water");

	if Generated.is_dir() {
		for File in crate::Walk::Files(&Generated, None) {
			match File.extension().and_then(|Item| Item.to_str()) {
				Some("json") => {
					let Value = crate::JSON::Read(&File).map_err(|Error| {
						format!("{}: {}", File.display(), Error)
					})?;

					let Object = Value.as_object().ok_or_else(|| {
						format!("{}: expected a JSON object", File.display())
					})?;

					for (Key, Value) in Object.iter() {
						Insert(&mut Out, Key);

						if let Some(Name) = Value.as_str() {
							Insert(&mut Out, Name);
						}
					}
				},

				Some("rs") => {
					if let Some(Stem) =
						File.file_stem().and_then(|Item| Item.to_str())
					{
						Insert(&mut Out, Stem);
					}
				},

				_ => {},
			}
		}
	}

	Ok(Out)
}

/// Resolves the events file: `<WaterDir>/Harness/events.json` when present,
/// else `<WaterDir>/events.json`.
fn Events_Path(WaterDir:&Path) -> Option<PathBuf> {
	let Harness = WaterDir.join("Harness").join("events.json");

	if Harness.is_file() {
		return Some(Harness);
	}

	let Direct = WaterDir.join("events.json");

	if Direct.is_file() {
		return Some(Direct);
	}

	None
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

/// Observed normalized surfaces from `Harness/events.json` or `events.json`
/// when present, otherwise tile receipt surfaces under `tiles/`. Unmatched
/// ports are kept verbatim. The flag reports whether an observation source was
/// present.
fn Observed_Of(
	WaterDir:&Path,

	Schema:&BTreeSet<String>,

	Dictionary:&BTreeSet<String>,
) -> Result<(BTreeSet<String>, BTreeSet<String>, bool), String> {
	let mut Out:BTreeSet<String> = BTreeSet::new();

	let mut Unmatched:BTreeSet<String> = BTreeSet::new();

	if let Some(EventsPath) = Events_Path(WaterDir) {
		let Text = crate::File::Read(&EventsPath)
			.map_err(|Error| format!("{}: {}", EventsPath.display(), Error))?;

		let Value = crate::JSON::Parse(&Text)
			.map_err(|Error| format!("{}: {}", EventsPath.display(), Error))?;

		let Rows = Event_Rows(&EventsPath, &Value)?;

		for (Index, Item) in Rows.iter().enumerate() {
			let Port = Item
				.get("Port")
				.and_then(|Item| Item.as_str())
				.ok_or_else(|| {
					format!(
						"{}: event {} missing string `Port`",
						EventsPath.display(),
						Index
					)
				})?;

			match Normalize_Preferred(Port, Schema, Dictionary) {
				Some(Name) => {
					Insert(&mut Out, &Name);
				},

				None => {
					Insert(&mut Unmatched, Port);
				},
			}
		}

		return Ok((Out, Unmatched, true));
	}

	let TilesDir = WaterDir.join("tiles");

	if TilesDir.is_dir() {
		let Files = crate::Walk::Files(&TilesDir, Some("json"));

		for File in Files.iter() {
			let Value = crate::JSON::Read(File)
				.map_err(|Error| format!("{}: {}", File.display(), Error))?;

			let Surface = Value
				.get("Surface")
				.or_else(|| Value.get("surface"))
				.and_then(|Item| Item.as_str())
				.ok_or_else(|| {
					format!(
						"{}: tile receipt missing string `Surface`",
						File.display()
					)
				})?;

			match Normalize_Preferred(Surface, Schema, Dictionary) {
				Some(Name) => {
					Insert(&mut Out, &Name);
				},

				None => {
					Insert(&mut Unmatched, Surface);
				},
			}
		}

		return Ok((Out, Unmatched, true));
	}

	Ok((Out, Unmatched, false))
}

/// Inserts a non-empty exact name verbatim.
fn Insert(Set:&mut BTreeSet<String>, Name:&str) {
	if !Name.is_empty() {
		Set.insert(Name.to_string());
	}
}
