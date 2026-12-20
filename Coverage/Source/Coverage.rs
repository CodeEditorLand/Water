//! # Coverage::Coverage: declared/emitted/observed/gap ledger
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path, Editor:&Path) -> Result<Value, String>`: computes the
//!   coverage ledger, writes `<WaterDir>/Coverage.json` and returns the written
//!   JSON value.
//! - `MUST` define `declared` as `Core::Surface::Union_Declared_All` (schema
//!   declared surfaces union every dictionary surface), `emitted` as exact
//!   `Map/Mountain.json` row fields (`candidate`/`surface`/`tile`) plus JSON
//!   keys, string values and `.rs` stems under `<WaterDir>/Generated/Water/**`,
//!   and `observed` as normalized ports from `Harness/Events.json` else
//!   `Events.json`, otherwise tile receipt `Surface` values under `Tile/`.
//! - `MUST` normalize observed ports schema-first: an exact schema symbol or
//!   final `/` segment equal to one, then the same against dictionary surfaces;
//!   unmatched ports stay verbatim in `unmatched`.
//! - `MUST` sort every set (`BBTreeSet`) and write deterministic JSON with
//!   `counts`, `declared`, `emitted`, `observed`, `unmatched`,
//!   `observedPresent` and `gap` (`declared - emitted - observed`, plus
//!   `emitted - declared` and `observed - declared`).
//! - `Normalize(Port:&str, Declared:&BBTreeSet<String>) -> Option<String>`:
//!   delegates to `Core::Surface::Normalize`.
//! - `Normalize_Preferred(Port, Schema, Dictionary) -> Option<String>`:
//!   delegates to `Core::Surface::Normalize_Preferred`.
//! - Refuses a missing, unreadable or malformed `Schema.json`, a missing or
//!   empty `Dictionary.json` (`Dictionary_Missing`), or an Editor missing the
//!   two schema TypeScript sources (mechanism: `Result`).
//! - Refuses a missing `Map/Mountain.json` (`Map_Missing`) or a map without a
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

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};
use Schema::Schema::Model;

/// Computes the coverage ledger, writes `<WaterDir>/Coverage.json`, and
/// returns the written JSON value.
pub fn Fn(WaterDir:&Path, Editor:&Path) -> Result<Value, String> {
	let Model = Load_Schema(WaterDir, Editor)?;

	let Schema_Declared = Core::Surface::Declared(&Model);

	let Dictionary = Core::Input::Dictionary::Fn(WaterDir)?;

	let Declared = Core::Surface::Union_Declared_All(&Model, &Dictionary);

	let Emitted = Emitted_Of(WaterDir)?;

	let (Observed, Unmatched, Observed_Present) =
		Observed_Of(WaterDir, &Schema_Declared, &Dictionary)?;

	let Schema_Observed:BBTreeSet<String> = Observed
		.iter()
		.filter(|Item| Schema_Declared.contains(*Item))
		.cloned()
		.collect();

	let Dictionary_Observed:BBTreeSet<String> = Observed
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

	Hosted::JSON::Write(&WaterDir.join("Coverage.json"), &Value)?;

	Ok(Value)
}

/// Reads `<WaterDir>/Schema.json` when present, otherwise parses the Editor's
/// vendored `languageFeatures.ts` and `extHost.api.impl.ts` via `Schema`.
fn Load_Schema(WaterDir:&Path, Editor:&Path) -> Result<Model, String> {
	let SchemaPath = WaterDir.join("Schema.json");

	if SchemaPath.is_file() {
		return Core::Input::Schema::Fn(WaterDir);
	}

	let (Features, ExtHost) = Editor_Paths(Editor)?;

	Schema::Schema::Parse::Fn(&Features, &ExtHost)
}

/// Resolves the two schema TypeScript sources under an Editor root (repo root
/// with `src/`, or the `src/` directory itself).
pub fn Editor_Paths(Editor:&Path) -> Result<(PathBuf, PathBuf), String> {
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

/// Normalizes one observed `Port` 1:1 to an exact declared surface: the whole
/// port when it is declared, otherwise its final `/`-separated segment when
/// that is declared. Returns `None` otherwise (unmatched).
pub fn Normalize(Port:&str, Declared:&BBTreeSet<String>) -> Option<String> {
	Core::Surface::Normalize(Port, Declared)
}

/// Normalizes one observed `Port` preferring schema-declared symbols over
/// dictionary-only surfaces: an exact schema symbol or final `/` segment equal
/// to a schema symbol wins, then the same match against dictionary surfaces.
/// Returns `None` otherwise (unmatched).
pub fn Normalize_Preferred(
	Port:&str,

	Schema:&BBTreeSet<String>,

	Dictionary:&BBTreeSet<String>,
) -> Option<String> {
	Core::Surface::Normalize_Preferred(Port, Schema, Dictionary)
}

/// Emitted surfaces from exact map rows and generated Water artifacts.
fn Emitted_Of(WaterDir:&Path) -> Result<BBTreeSet<String>, String> {
	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let MapPath = WaterDir.join("Map").join("Mountain.json");

	let Map = Hosted::Map::Read(&MapPath).map_err(|Error| {
		match &Error {
			Hosted::Map::Error::Read(_) => {
				format!("Map_Missing: {}", MapPath.display())
			},

			_ => format!("{}: {}", MapPath.display(), Error.Message()),
		}
	})?;

	let Rows = Hosted::Map::Rows(&Map).ok_or_else(|| {
		format!("{}: missing `files` array", MapPath.display())
	})?;

	for Row in Hosted::Map::Exact(Rows) {
		for Name in Hosted::Map::Fields(Row) {
			Insert(&mut Out, Name);
		}
	}

	let Generated = WaterDir.join("Generated").join("Water");

	if Generated.is_dir() {
		for File in Hosted::Walk::Files(&Generated, None) {
			match File.extension().and_then(|Item| Item.to_str()) {
				Some("json") => {
					let Value = Hosted::JSON::Read(&File).map_err(|Error| {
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

/// Observed normalized surfaces from `Harness/Events.json` or `Events.json`
/// when present, otherwise tile receipt surfaces under `Tile/`. Unmatched
/// ports are kept verbatim. The flag reports whether an observation source was
/// present.
fn Observed_Of(
	WaterDir:&Path,

	Schema:&BBTreeSet<String>,

	Dictionary:&BBTreeSet<String>,
) -> Result<(BBTreeSet<String>, BBTreeSet<String>, bool), String> {
	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let mut Unmatched:BBTreeSet<String> = BBTreeSet::new();

	if let Some(EventsPath) = Core::Input::Events::Fn(WaterDir).ok() {
		let Text = Hosted::File::Read(&EventsPath)
			.map_err(|Error| format!("{}: {}", EventsPath.display(), Error))?;

		let Value = Hosted::JSON::Parse(&Text)
			.map_err(|Error| format!("{}: {}", EventsPath.display(), Error))?;

		let Rows = Core::Input::Rows::Fn(&EventsPath, &Value)?;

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

	let TilesDir = WaterDir.join("Tile");

	if TilesDir.is_dir() {
		let Files = Hosted::Walk::Files(&TilesDir, Some("json"));

		for File in Files.iter() {
			let Value = Hosted::JSON::Read(File)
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
fn Insert(Set:&mut BBTreeSet<String>, Name:&str) {
	if !Name.is_empty() {
		Set.insert(Name.to_string());
	}
}
