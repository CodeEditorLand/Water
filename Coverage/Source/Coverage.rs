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
//!   `observedPresent`, `policySkipped`, `unobservable`, `control` and `gap`
//!   (`declared - emitted - observed`, plus `emitted - declared` and `observed
//!   - declared`).
//! - `MUST` derive the route-declared set from `Dictionary.json` surfaces,
//!   `Protocol.json` shapes (`shapeSignatures`, falling back to `shapeMethods`
//!   keys) as `ExtHostRPC/<Shape>`, schema namespace methods and exported API
//!   functions as `VSCodeAPI/<ns>/<name>` (mechanism: `Route_Declared_Of`).
//! - `MUST` write the route partition under `route`: `declared`, `observed`,
//!   `policySkipped`, `unobservable`, `control`, `gap`, `unmatched`,
//!   `policyMissing` and `counts`, where every route-declared surface is
//!   classified into exactly one of observed, policySkipped, unobservable,
//!   control or gap (`declared = observed union policySkipped union
//!   unobservable union control union gap`; a control surface is never also a
//!   gap) and `unmatched` stays verbatim (mechanism: `Route_Declared_Of`,
//!   `Route_Gap`).
//! - `MUST` read `<WaterDir>/Policy.json` `surfaces[].Surface` as the Policy
//!   coverage set and compute `route/policyMissing` as every route-declared
//!   surface absent from it, excluding `control` and `policySkipped`
//!   (mechanism: `Policy_Surfaces_Of`, `Policy_Missing`).
//! - `MUST` read optional `<WaterDir>/Unobservable.json` as a JSON array of
//!   `{Surface, Witness}` rows, refusing a non-array shape, a non-string or
//!   empty `Surface`, or a missing/empty `Witness`; rows whose `Surface` is
//!   route-declared join `route/unobservable` and leave `route/gap` (mechanism:
//!   `Unobservable_Of`).
//! - `Check(WaterDir:&Path) -> Result<String, String>`: hard route gate over
//!   `<WaterDir>/Coverage.json`; succeeds only when `route/gap`,
//!   `route/policyMissing` and `unmatched` are empty, otherwise returns a
//!   detail naming the gap, policy-missing and unmatched counts and samples
//!   (mechanism: `Result`).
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

use bbtree::unsync::{BBTreeMap, BBTreeSet};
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

	let Shape_Of = Shape_Of_Method(WaterDir);

	let Proxy_Order = Proxy_Order_Of(WaterDir);

	let Policy_Skipped = Policy_Skipped_Of(WaterDir)?;

	let Policy_Surfaces = Policy_Surfaces_Of(WaterDir)?;

	let Unobservable = Unobservable_Of(WaterDir)?;

	let Route_Declared = Route_Declared_Of(WaterDir, &Model, &Dictionary);

	let (Observed, Unmatched, Control, Observed_Present) = Observed_Of(
		WaterDir,
		&Schema_Declared,
		&Dictionary,
		&Route_Declared,
		&Shape_Of,
		&Proxy_Order,
	)?;

	let Route_Observed:BBTreeSet<String> = Route_Declared
		.iter()
		.filter(|Item| {
			Observed.contains(*Item)
				|| Observed
					.iter()
					.any(|Name| Item.ends_with(&format!("/{Name}")))
		})
		.cloned()
		.collect();

	let Route_Policy:BBTreeSet<String> = Policy_Skipped
		.iter()
		.filter(|Item| Route_Declared.contains(*Item))
		.cloned()
		.collect();

	let Policy_Missing:Vec<String> = Route_Declared
		.iter()
		.filter(|Item| {
			!Policy_Surfaces.contains(*Item)
				&& !Control.contains(*Item)
				&& !Route_Policy.contains(*Item)
		})
		.cloned()
		.collect();

	let Route_Unobservable:BBTreeSet<String> = Unobservable
		.iter()
		.filter(|Item| Route_Declared.contains(*Item))
		.cloned()
		.collect();

	let Route_Gap:Vec<String> = Route_Declared
		.iter()
		.filter(|Item| {
			!Route_Observed.contains(*Item)
				&& !Route_Policy.contains(*Item)
				&& !Route_Unobservable.contains(*Item)
				&& !Control.contains(*Item)
		})
		.cloned()
		.collect();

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
		"control": Control.iter().collect::<Vec<&String>>(),
		"counts": {
			"control": Control.len(),
			"declared": Declared.len(),
			"dictionaryDeclared": Dictionary.len(),
			"dictionaryObserved": Dictionary_Observed.len(),
			"emitted": Emitted.len(),
			"gap": Gap_Declared.len(),
			"observed": Observed.len(),
			"policySkipped": Policy_Skipped.len(),
			"routeDeclared": Route_Declared.len(),
			"routeGap": Route_Gap.len(),
			"routeObserved": Route_Observed.len(),
			"schemaDeclared": Schema_Declared.len(),
			"schemaObserved": Schema_Observed.len(),
			"unmatched": Unmatched.len(),
			"unobservable": Route_Unobservable.len(),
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
		"policySkipped": Policy_Skipped.iter().collect::<Vec<&String>>(),
		"route": {
			"control": Control.iter().collect::<Vec<&String>>(),
			"counts": {
				"control": Control.len(),
				"declared": Route_Declared.len(),
				"gap": Route_Gap.len(),
				"observed": Route_Observed.len(),
				"policyMissing": Policy_Missing.len(),
				"policySkipped": Route_Policy.len(),
				"unmatched": Unmatched.len(),
				"unobservable": Route_Unobservable.len(),
			},
			"declared": Route_Declared.iter().collect::<Vec<&String>>(),
			"gap": Route_Gap,
			"observed": Route_Observed.iter().collect::<Vec<&String>>(),
			"policyMissing": Policy_Missing,
			"policySkipped": Route_Policy.iter().collect::<Vec<&String>>(),
			"unobservable": Route_Unobservable.iter().collect::<Vec<&String>>(),
		},
		"unmatched": Unmatched.iter().collect::<Vec<&String>>(),
		"unobservable": Route_Unobservable.iter().collect::<Vec<&String>>(),
	});

	Hosted::JSON::Write::Fn(&WaterDir.join("Coverage.json"), &Value)?;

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

	let Map = Hosted::Map::Read::Fn(&MapPath).map_err(|Error| {
		match &Error {
			Hosted::Map::Error::Enum::Read(_) => {
				format!("Map_Missing: {}", MapPath.display())
			},

			_ => format!("{}: {}", MapPath.display(), Error.Message()),
		}
	})?;

	let Rows = Hosted::Map::Rows::Fn(&Map).ok_or_else(|| {
		format!("{}: missing `files` array", MapPath.display())
	})?;

	for Row in Hosted::Map::Exact::Fn(Rows) {
		for Name in Hosted::Map::Fields::Fn(Row) {
			Insert(&mut Out, Name);
		}
	}

	let Generated = WaterDir.join("Generated").join("Water");

	if Generated.is_dir() {
		for File in Hosted::Walk::Files::Fn(&Generated, None) {
			match File.extension().and_then(|Item| Item.to_str()) {
				Some("json") => {
					let Value =
						Hosted::JSON::Read::Fn(&File).map_err(|Error| {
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

	Route:&BBTreeSet<String>,

	Shape_Of:&BBTreeMap<String, Vec<String>>,

	Proxy_Order:&[String],
) -> Result<
	(BBTreeSet<String>, BBTreeSet<String>, BBTreeSet<String>, bool),
	String,
> {
	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let mut Unmatched:BBTreeSet<String> = BBTreeSet::new();

	let mut Control:BBTreeSet<String> = BBTreeSet::new();

	if let Some(EventsPath) = Core::Input::Events::Fn(WaterDir).ok() {
		let Text = Hosted::File::Read::Fn(&EventsPath)
			.map_err(|Error| format!("{}: {}", EventsPath.display(), Error))?;

		let Value = Hosted::JSON::Parse::Fn(&Text)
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

			if Port == "CDP/switch" {
				Insert(&mut Control, Port);

				continue;
			}

			if let Some(Name) = Normalize_Port(
				Port,
				Schema,
				Dictionary,
				Route,
				Shape_Of,
				Proxy_Order,
			) {
				Insert(&mut Out, &Name);
			} else {
				Insert(&mut Unmatched, Port);
			}
		}

		return Ok((Out, Unmatched, Control, true));
	}

	let TilesDir = WaterDir.join("Tile");

	if TilesDir.is_dir() {
		let Files = Hosted::Walk::Files::Fn(&TilesDir, Some("json"));

		for File in Files.iter() {
			let Value = Hosted::JSON::Read::Fn(File)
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

			if let Some(Name) = Normalize_Port(
				Surface,
				Schema,
				Dictionary,
				Route,
				Shape_Of,
				Proxy_Order,
			) {
				Insert(&mut Out, &Name);
			} else {
				Insert(&mut Unmatched, Surface);
			}
		}

		return Ok((Out, Unmatched, Control, true));
	}

	Ok((Out, Unmatched, Control, false))
}

/// Normalizes one observed port through its canonical runtime identity.
fn Normalize_Port(
	Port:&str,

	Schema:&BBTreeSet<String>,

	Dictionary:&BBTreeSet<String>,

	Route:&BBTreeSet<String>,

	Shape_Of:&BBTreeMap<String, Vec<String>>,

	Proxy_Order:&[String],
) -> Option<String> {
	if let Some(Name) = Normalize_Preferred(Port, Schema, Dictionary) {
		return Some(Name);
	}

	if let Some(Canonical) = Canonical_Port(Port, Shape_Of, Proxy_Order) {
		if Route.contains(&Canonical) {
			return Some(Canonical);
		}

		if let Some(Name) = Normalize_Preferred(&Canonical, Schema, Dictionary)
		{
			return Some(Name);
		}
	}

	if let Some(Canonical) = Canonical_Port_By_Method(Port, Shape_Of) {
		if Route.contains(&Canonical) {
			return Some(Canonical);
		}

		if let Some(Name) = Normalize_Preferred(&Canonical, Schema, Dictionary)
		{
			return Some(Name);
		}
	}

	if Route.contains(Port) {
		return Some(Port.to_string());
	}

	None
}

/// Fallback for proxy identifiers whose context key differs from their shape
/// interface name (e.g. `MainThreadChatSkills` ->
/// `MainThreadLanguageModelToolsShape`).
///
/// Shared with `Parity::Load_Events` for the same reason as `Canonical_Port`.
pub fn Canonical_Port_By_Method(
	Port:&str,

	Shape_Of:&BBTreeMap<String, Vec<String>>,
) -> Option<String> {
	let Parts:Vec<&str> = Port.split('/').collect();

	if Parts.len() < 3 || Parts[0] != "ExtHostRPC" {
		return None;
	}

	let Shapes = Shape_Of.get(Parts[2])?;

	if Shapes.len() == 1 {
		return Some(format!("ExtHostRPC/{}", Shapes[0]));
	}

	None
}

/// Maps runtime ports to their canonical declared identity:
/// `ExtHostRPC/<numeric id>/$method` -> `ExtHostRPC/<Shape>`,
/// `ExtHostRPC/MainThread<X>/$method` -> `ExtHostRPC/MainThread<X>Shape`,
/// `Node/<builtin>/<method>` -> `Node/<builtin>`.
///
/// Shared with `Parity::Load_Events` so observed gRPC calls normalize to the
/// same surfaces here and in the replay ledger.
pub fn Canonical_Port(
	Port:&str,

	Shape_Of:&BBTreeMap<String, Vec<String>>,

	Proxy_Order:&[String],
) -> Option<String> {
	let Parts:Vec<&str> = Port.split('/').collect();

	if Parts.len() >= 3 && Parts[0] == "ExtHostRPC" {
		let Segment = Parts[1];

		let Method = Parts[2];

		if Segment.starts_with("MainThread") {
			let Shape = if let Some(Stem) = Segment.strip_suffix('2') {
				format!("{Stem}Shape2")
			} else if Segment.ends_with("Shape") {
				Segment.to_string()
			} else {
				format!("{Segment}Shape")
			};

			return Some(format!("ExtHostRPC/{Shape}"));
		}

		if let Ok(Index) = Segment.parse::<usize>() {
			if Index >= 1 && Index <= Proxy_Order.len() {
				return Some(format!("ExtHostRPC/{}", Proxy_Order[Index - 1]));
			}
		}

		if Segment.ends_with("Shape") {
			return Some(format!("ExtHostRPC/{}", Segment));
		}

		if let Some(Shapes) = Shape_Of.get(Method) {
			if Shapes.len() == 1 {
				return Some(format!("ExtHostRPC/{}", Shapes[0]));
			}
		}
	}

	if Parts.len() >= 3 && Parts[0] == "Node" {
		return Some(format!("Node/{}", Parts[1]));
	}

	None
}

/// Reads `<WaterDir>/Protocol.json` `shapeMethods` as method -> shapes.
pub fn Shape_Of_Method(WaterDir:&Path) -> BBTreeMap<String, Vec<String>> {
	let mut Out:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	let Path = WaterDir.join("Protocol.json");

	let Ok(Text) = Hosted::File::Read::Fn(&Path) else {
		return Out;
	};

	let Ok(Value) = Hosted::JSON::Parse::Fn(&Text) else {
		return Out;
	};

	let Some(Map) = Value.get("shapeMethods").and_then(|Item| Item.as_object())
	else {
		return Out;
	};

	for (Shape, Methods) in Map.iter() {
		let Some(List) = Methods.as_array() else {
			continue;
		};

		for Method in List.iter().filter_map(|Item| Item.as_str()) {
			Out.entry(Method.to_string()).or_default().push(Shape.clone());
		}
	}

	Out
}

/// Reads `<WaterDir>/Protocol.json` `proxyOrder` in `MainContext` order.
pub fn Proxy_Order_Of(WaterDir:&Path) -> Vec<String> {
	let Path = WaterDir.join("Protocol.json");

	let Ok(Text) = Hosted::File::Read::Fn(&Path) else {
		return Vec::new();
	};

	let Ok(Value) = Hosted::JSON::Parse::Fn(&Text) else {
		return Vec::new();
	};

	Value
		.get("proxyOrder")
		.and_then(|Item| Item.as_array())
		.map(|List| {
			List.iter()
				.filter_map(|Item| Item.as_str().map(String::from))
				.collect()
		})
		.unwrap_or_default()
}

/// Reads `<WaterDir>/Policy.json` rows marked `Skip`/`Strategy: Skip`.
fn Policy_Skipped_Of(WaterDir:&Path) -> Result<BBTreeSet<String>, String> {
	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let Path = WaterDir.join("Policy.json");

	let Ok(Text) = Hosted::File::Read::Fn(&Path) else {
		return Ok(Out);
	};

	let Value = Hosted::JSON::Parse::Fn(&Text)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Some(Rows) = Value.get("surfaces").and_then(|Item| Item.as_array())
	else {
		return Ok(Out);
	};

	for Row in Rows {
		if !(Row.get("Skip").and_then(|Item| Item.as_bool()).unwrap_or(false)
			|| Row.get("Strategy").and_then(|Item| Item.as_str())
				== Some("Skip"))
		{
			continue;
		}

		if let Some(Name) = Row.get("Surface").and_then(|Item| Item.as_str()) {
			Insert(&mut Out, Name);
		}
	}

	Ok(Out)
}

/// Reads `<WaterDir>/Policy.json` `surfaces[].Surface` names.
fn Policy_Surfaces_Of(WaterDir:&Path) -> Result<BBTreeSet<String>, String> {
	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let Path = WaterDir.join("Policy.json");

	let Ok(Text) = Hosted::File::Read::Fn(&Path) else {
		return Ok(Out);
	};

	let Value = Hosted::JSON::Parse::Fn(&Text)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Some(Rows) = Value.get("surfaces").and_then(|Item| Item.as_array())
	else {
		return Ok(Out);
	};

	for Row in Rows {
		if let Some(Name) = Row.get("Surface").and_then(|Item| Item.as_str()) {
			Insert(&mut Out, Name);
		}
	}

	Ok(Out)
}

/// Reads optional `<WaterDir>/Unobservable.json` rows `{Surface, Witness}`
/// (a JSON array) and returns the classified surfaces.
fn Unobservable_Of(WaterDir:&Path) -> Result<BBTreeSet<String>, String> {
	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let Path = WaterDir.join("Unobservable.json");

	if !Path.is_file() {
		return Ok(Out);
	}

	let Text = Hosted::File::Read::Fn(&Path)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Value = Hosted::JSON::Parse::Fn(&Text)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Rows = Value.as_array().ok_or_else(|| {
		format!("{}: expected an array of unobservable rows", Path.display())
	})?;

	for (Index, Row) in Rows.iter().enumerate() {
		let Surface = Row
			.get("Surface")
			.and_then(|Item| Item.as_str())
			.filter(|Item| !Item.trim().is_empty())
			.ok_or_else(|| {
				format!(
					"{}: unobservable row {} missing non-empty string `Surface`",
					Path.display(),
					Index
				)
			})?;

		if Row
			.get("Witness")
			.and_then(|Item| Item.as_str())
			.map(|Item| Item.trim().is_empty())
			.unwrap_or(true)
		{
			return Err(format!(
				"{}: unobservable row {} missing non-empty string `Witness`",
				Path.display(),
				Index
			));
		}

		Insert(&mut Out, Surface);
	}

	Ok(Out)
}

/// Candidate surfaces from the dictionary plus schema namespace methods and
/// exported API functions, keyed by their exact `VSCodeAPI/<ns>/<name>` path.
fn Route_Declared_Of(
	WaterDir:&Path,

	Model:&Model,

	Dictionary:&BBTreeSet<String>,
) -> BBTreeSet<String> {
	let mut Out = Dictionary.clone();

	let Protocol_Path = WaterDir.join("Protocol.json");

	if let Ok(Text) = Hosted::File::Read::Fn(&Protocol_Path) {
		if let Ok(Value) = Hosted::JSON::Parse::Fn(&Text) {
			// `shapeSignatures` covers every `*Shape` interface (including
			// digit-suffixed shapes); `shapeMethods` is the fallback when a
			// producer writes only the exact `$` method lists.
			let Shapes = Value
				.get("shapeSignatures")
				.and_then(|Item| Item.as_object())
				.or_else(|| {
					Value.get("shapeMethods").and_then(|Item| Item.as_object())
				});

			if let Some(Shapes) = Shapes {
				for Shape in Shapes.keys() {
					Insert(&mut Out, &format!("ExtHostRPC/{Shape}"));
				}
			}
		}
	}

	for Method in Model.Methods.iter() {
		if Method.Namespace.is_empty() || Method.Name.is_empty() {
			continue;
		}

		Insert(
			&mut Out,
			&format!("VSCodeAPI/{}/{}", Method.Namespace, Method.Name),
		);
	}

	for API in Model.API.iter() {
		if API.Namespace.is_empty() || API.Name.is_empty() {
			continue;
		}

		Insert(&mut Out, &format!("VSCodeAPI/{}/{}", API.Namespace, API.Name));
	}

	Out
}

/// Hard route gate: `gap == 0`, `policyMissing == 0` and `unmatched == 0`.
pub fn Check(WaterDir:&Path) -> Result<String, String> {
	let Path = WaterDir.join("Coverage.json");

	let Value = Hosted::JSON::Read::Fn(&Path)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Gap = Value
		.pointer("/route/gap")
		.and_then(|Item| Item.as_array())
		.cloned()
		.unwrap_or_default();

	let Policy_Missing = Value
		.pointer("/route/policyMissing")
		.and_then(|Item| Item.as_array())
		.cloned()
		.unwrap_or_default();

	let Unmatched = Value
		.get("unmatched")
		.and_then(|Item| Item.as_array())
		.cloned()
		.unwrap_or_default();

	if !Gap.is_empty() || !Policy_Missing.is_empty() || !Unmatched.is_empty() {
		return Err(format!(
			"route gap {} policyMissing {} unmatched {} (gap sample: {:?}; \
			 policyMissing sample: {:?}; unmatched sample: {:?})",
			Gap.len(),
			Policy_Missing.len(),
			Unmatched.len(),
			Gap.iter()
				.take(5)
				.filter_map(|Item| Item.as_str())
				.collect::<Vec<_>>(),
			Policy_Missing
				.iter()
				.take(5)
				.filter_map(|Item| Item.as_str())
				.collect::<Vec<_>>(),
			Unmatched
				.iter()
				.take(5)
				.filter_map(|Item| Item.as_str())
				.collect::<Vec<_>>()
		));
	}

	let Counts = Value.pointer("/route/counts").cloned().unwrap_or(Value::Null);

	Ok(format!(
		"route declared {} observed {} policySkipped {} unobservable {} control \
		 {} gap 0 policyMissing 0 unmatched 0",
		Counts.get("declared").and_then(|Item| Item.as_u64()).unwrap_or(0),
		Counts.get("observed").and_then(|Item| Item.as_u64()).unwrap_or(0),
		Counts.get("policySkipped").and_then(|Item| Item.as_u64()).unwrap_or(0),
		Counts.get("unobservable").and_then(|Item| Item.as_u64()).unwrap_or(0),
		Counts.get("control").and_then(|Item| Item.as_u64()).unwrap_or(0),
	))
}

/// Inserts a non-empty exact name verbatim.
fn Insert(Set:&mut BBTreeSet<String>, Name:&str) {
	if !Name.is_empty() {
		Set.insert(Name.to_string());
	}
}
