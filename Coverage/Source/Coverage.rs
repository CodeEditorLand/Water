//! # WaterCoverage::Coverage: declared/emitted/observed/gap ledger
//!
//! ## What this is
//!
//! Computes the coverage ledger for a Water directory and writes
//! `<WaterDir>/coverage.json`:
//!
//! - `Declared`: schema interface fields, interface methods and `languages`
//!   `register*Provider` methods (from `<WaterDir>/schema.json`, or parsed from
//!   the Editor's vendored TypeScript sources through `WaterSchema`) union the
//!   exact `<WaterDir>/dictionary.json` `surfaces` (deduplicated, sorted).
//!   Counts report `declared` (the union), `schemaDeclared` and
//!   `dictionaryDeclared`.
//! - `Emitted`: surfaces from exact `maps/Mountain.json` rows
//!   (`candidate`/`surface`/`tile`; `fuzzy`/`none` rows are gap rows and are
//!   not emitted) plus identifiers from generated files under
//!   `<WaterDir>/Generated/Water/**` (JSON keys and string values, `.rs` file
//!   stems).
//! - `Observed`: normalized ports from `<WaterDir>/Harness/events.json` when
//!   present, else `<WaterDir>/events.json` (drained `{events}` or plain
//!   array), otherwise surfaces from tile receipts under
//!   `<WaterDir>/tiles/**/*.json`. Normalization is exact and schema-first: an
//!   exact schema symbol or final `/`-separated segment equal to a schema
//!   symbol wins, then the same match against dictionary-only surfaces.
//!   Unmatched ports are kept verbatim in `unmatched`; dictionary-only observed
//!   surfaces are counted separately (`dictionaryObserved`) while `observed`
//!   stays the total union.
//! - `Gap`: `declared - emitted - observed`, plus sorted over-reporting lists
//!   (`emitted - declared`, `observed - declared`).
//!
//! Every set is a `BTreeSet`, so lists are sorted and output is deterministic.
//!
//! ## What it refuses
//!
//! - A `schema.json` that is unreadable or malformed, a missing or malformed
//!   `dictionary.json` (`Dictionary_Missing`), or an Editor without the two
//!   schema TypeScript sources: returned as `Err` naming the path.
//! - A missing `maps/Mountain.json`: `Map_Missing`.
//! - A malformed map, generated JSON, events file or tile receipt: returned as
//!   `Err` naming the file.

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use serde_json::{Value, json};
use WaterSchema::Schema::Model;

/// Computes the coverage ledger, writes `<WaterDir>/coverage.json`, and
/// returns the written JSON value.
pub fn Fn(WaterDir:&Path, Editor:&Path) -> Result<Value, String> {
	let Model = Load_Schema(WaterDir, Editor)?;

	let Schema_Declared = Declared_Of(&Model);

	let Dictionary = Load_Dictionary(WaterDir)?;

	let Declared = Union_Declared(&Schema_Declared, &Dictionary);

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
/// vendored `languageFeatures.ts` and `extHost.api.impl.ts` via `WaterSchema`.
fn Load_Schema(WaterDir:&Path, Editor:&Path) -> Result<Model, String> {
	let SchemaPath = WaterDir.join("schema.json");

	if SchemaPath.is_file() {
		let Value = crate::JSON::Read(&SchemaPath)
			.map_err(|Error| format!("{}: {}", SchemaPath.display(), Error))?;

		return serde_json::from_value::<Model>(Value)
			.map_err(|Error| format!("{}: {}", SchemaPath.display(), Error));
	}

	let (Features, ExtHost) = Editor_Paths(Editor)?;

	WaterSchema::Schema::Parse::Fn(&Features, &ExtHost)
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

/// Exact schema fields and methods, deduplicated and sorted.
fn Declared_Of(Model:&Model) -> BTreeSet<String> {
	let mut Out:BTreeSet<String> = BTreeSet::new();

	for Interface in Model.Interfaces.iter() {
		for Field in Interface.Fields.iter() {
			Insert(&mut Out, &Field.Name);
		}

		for Method in Interface.Methods.iter() {
			Insert(&mut Out, &Method.Name);
		}
	}

	for Method in Model.Methods.iter() {
		Insert(&mut Out, &Method.Name);
	}

	Out
}

/// Reads `<WaterDir>/dictionary.json` `surfaces` into exact deduplicated names.
fn Load_Dictionary(WaterDir:&Path) -> Result<BTreeSet<String>, String> {
	let Path = WaterDir.join("dictionary.json");

	let Text = crate::File::Read(&Path)
		.map_err(|_| format!("Dictionary_Missing: {}", Path.display()))?;

	let Value = crate::JSON::Parse(&Text)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Items =
		Value.get("surfaces").and_then(|Item| Item.as_array()).ok_or_else(
			|| format!("{}: missing `surfaces` array", Path.display()),
		)?;

	let mut Out:BTreeSet<String> = BTreeSet::new();

	for Item in Items.iter() {
		let Name = Item.as_str().ok_or_else(|| {
			format!("{}: `surfaces` entry is not a string", Path.display())
		})?;

		Insert(&mut Out, Name);
	}

	if Out.is_empty() {
		return Err(format!("Dictionary_Missing: {}", Path.display()));
	}

	Ok(Out)
}

/// Declared surfaces for the ledger: exact schema names union dictionary
/// surfaces, deduplicated and sorted.
fn Union_Declared(
	Schema_Declared:&BTreeSet<String>,

	Dictionary:&BTreeSet<String>,
) -> BTreeSet<String> {
	let mut Out = Schema_Declared.clone();

	Out.extend(Dictionary.iter().cloned());

	Out
}

/// Normalizes one observed `Port` 1:1 to an exact declared surface: the whole
/// port when it is declared, otherwise its final `/`-separated segment when
/// that is declared. Returns `None` otherwise (unmatched).
pub fn Normalize(Port:&str, Declared:&BTreeSet<String>) -> Option<String> {
	if Declared.contains(Port) {
		return Some(Port.to_string());
	}

	let Last = Port.rsplit('/').next()?;

	if Last != Port && Declared.contains(Last) {
		return Some(Last.to_string());
	}

	None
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
	if let Some(Name) = Normalize(Port, Schema) {
		return Some(Name);
	}

	Normalize(Port, Dictionary)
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
