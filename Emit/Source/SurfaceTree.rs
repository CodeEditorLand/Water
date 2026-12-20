//! # Emit::SurfaceTree: write one Element's typed TypeScript surface tree
//!
//! ## Contract
//!
//! - `Elements() -> &'static [&'static str]`: the sorted Element names that
//!   consume the shared TypeScript surface tree (`Wind` only); `Emit::Fn` loops
//!   this list and skips absent dirs.
//! - `Write_Element(<Element>, <WaterDir>, <Name>) -> Result<usize, String>`
//!   reads `<WaterDir>/SurfaceTable.json` (the shared `Core::Surface::Table`
//!   identity rows) plus optional
//!   `<WaterDir>/{Policy,Shortcuts,UI,Protocol}.json` and writes
//!   `<Element>/Configuration/Generated/SurfaceTable.ts`, `Module.ts` and the
//!   present typed tables `Policy.ts`/`Shortcuts.ts`/`UI.ts`/ `Protocol.ts`,
//!   returning the number of generated files emitted.
//! - `MUST` emit `SurfaceTable.ts` with the exact shared `SURFACE_TABLE` rows,
//!   a `SurfaceRow` interface, a literal `SurfaceID` union derived from the
//!   rows, `SURFACE_IDS`, a `SURFACE_BY_ID` registry and `FindSurface`.
//! - `MUST` emit the present typed tables from `Emit::Tables` and re-export
//!   every emitted module from `Module.ts` in sorted order.
//! - `MUST` scaffold `<Element>/Configuration/Override/README.md` when the
//!   override root has no README; authored override files are never
//!   overwritten.
//! - `MUST` write a sorted `.Water_Emit.json` manifest and remove stale files
//!   recorded in the previous manifest while preserving non-manifest files.
//! - `MUST` filter the `SurfaceTable.json` rows and optional policy/shortcut
//!   table rows to the `ProductTile` set from `RouteState.json`, then gate
//!   every remaining surface against `RouteState.json` (`Gate::Require`) before
//!   any file is written.
//! - Refuses a missing/malformed `SurfaceTable.json`, a duplicate row ID, a
//!   non-schema surface row shape, a non-callable/non-field kind, or a
//!   malformed optional table artifact (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Optional typed tables are emitted only when their source JSON exists; an
//!   absent source leaves no table and stale cleanup removes a previous copy.
//! - Does not parse or typecheck TypeScript; the Element's own `tsconfig.check`
//!   verifies the generated tree.
//!
//! Because: `Wind` is the single owner of the shared surface tree; other
//! Elements (such as `Sky`) resolve it from `@codeeditorland/wind` instead of
//! keeping duplicate generated copies.

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::Value;

/// Manifest file recording the relative paths this generator emitted.
const MANIFEST:&str = ".Water_Emit.json";

/// Sorted Element names that consume the shared TypeScript surface tree.
///
/// `Wind` is the single owner; other Elements resolve the table from the
/// `@codeeditorland/wind` package instead of receiving duplicate copies.
pub fn Elements() -> &'static [&'static str] { &["Wind"] }

/// Returns the sorted unique surface names from
/// `<WaterDir>/SurfaceTable.json`.
///
/// # Errors
///
/// Returns `SurfaceTable_Missing` or `SurfaceTable_Invalid` when the shared
/// table is absent or malformed.
pub fn Surfaces(WaterDir:&Path) -> Result<Vec<String>, String> {

	let Rows = Read_Rows(WaterDir)?;

	let Out:BBTreeSet<String> =
		Rows.into_iter().map(|Row| Row.Surface).collect();

	Ok(Out.into_iter().collect())
}

/// One shared surface identity row read from `SurfaceTable.json`.
struct Row {

	/// Exact surface identity.
	ID:String,

	/// Canonical surface identity.
	Surface:String,

	/// Callable or field.
	Kind:String,

	/// Owning interface, namespace or path prefix.
	Namespace:String,

	/// Leaf name.
	Name:String,

	/// Whether the schema declares the identity.
	Declared:bool,

	/// Whether the dictionary observes the identity.
	Observed:bool,
}

/// Reads a required string field from a surface row.
fn Field(Row:&Value, Name:&str) -> Result<String, String> {

	Row.get(Name)
		.and_then(Value::as_str)
		.map(str::to_string)
		.ok_or_else(|| format!("SurfaceTable_Invalid:{}", Name))
}

/// Reads a required boolean field from a surface row.
fn Flag(Row:&Value, Name:&str) -> Result<bool, String> {

	Row.get(Name)
		.and_then(Value::as_bool)
		.ok_or_else(|| format!("SurfaceTable_Invalid:{}", Name))
}

/// Reads and validates `<WaterDir>/SurfaceTable.json` into id-sorted rows.
fn Read_Rows(WaterDir:&Path) -> Result<Vec<Row>, String> {

	let Path = WaterDir.join("SurfaceTable.json");

	let Text = Hosted::File::Read(&Path)
		.map_err(|_| format!("SurfaceTable_Missing:{}", Path.display()))?;

	let Value = Hosted::JSON::Parse(&Text)
		.map_err(|Error| format!("SurfaceTable_Invalid:{}", Error))?;

	let List = Value
		.get("surfaces")
		.and_then(Value::as_array)
		.ok_or_else(|| "SurfaceTable_Invalid:surfaces".to_string())?;

	let mut Rows:BBTreeMap<String, Row> = BBTreeMap::new();

	for Item in List.iter() {
		let ID = Field(Item, "id")?;

		let Surface = Field(Item, "surface")?;

		let Kind = Field(Item, "kind")?;

		let Namespace = Field(Item, "namespace")?;

		let Name = Field(Item, "name")?;

		let Declared = Flag(Item, "declared")?;

		let Observed = Flag(Item, "observed")?;

		if ID.is_empty() || Surface.is_empty() {
			return Err("SurfaceTable_Invalid:empty_id".into());
		}

		if Kind != "callable" && Kind != "field" {
			return Err(format!("SurfaceTable_Invalid:kind:{}", Kind));
		}

		let Row = Row {
			ID:ID.clone(),

			Surface,

			Kind,

			Namespace,

			Name,

			Declared,

			Observed,
		};

		if Rows.insert(ID.clone(), Row).is_some() {
			return Err(format!("SurfaceTable_Duplicate:{}", ID));
		}
	}

	Ok(Rows.into_values().collect())
}

/// Renders one compact JSON row matching the shared `SurfaceTable` shape.
fn Row_Text(Row:&Row) -> String {

	format!(
		"{{\"declared\":{},\"id\":{},\"kind\":{},\"name\":{},\"namespace\":{},\"observed\":{},\"surface\":{}}}",

		Row.Declared,

		Hosted::TS::Quote(&Row.ID),

		Hosted::TS::Quote(&Row.Kind),

		Hosted::TS::Quote(&Row.Name),

		Hosted::TS::Quote(&Row.Namespace),

		Row.Observed,

		Hosted::TS::Quote(&Row.Surface)
	)
}

/// Renders `Configuration/Generated/SurfaceTable.ts` from the rows.
fn Surface_Source(Rows:&[Row]) -> String {

	let Entries = Rows
		.iter()
		.map(|Row| format!("\t{}", Row_Text(Row)))
		.collect::<Vec<_>>()
		.join(",\n");

	let mut Out = Hosted::Text::Builder::New();

	Out.Line("");

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Interface(
		"SurfaceRow",

		&[
			Hosted::TS::Field("declared", "boolean", true),

			Hosted::TS::Field("id", "string", true),

			Hosted::TS::Field("kind", "\"callable\" | \"field\"", true),

			Hosted::TS::Field("name", "string", true),

			Hosted::TS::Field("namespace", "string", true),

			Hosted::TS::Field("observed", "boolean", true),

			Hosted::TS::Field("surface", "string", true),
		],
	)));

	Out.Line("");

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Const(
		"SURFACE_TABLE",

		None,

		&format!("[\n{}\n] as const satisfies readonly SurfaceRow[]", Entries),
	)));

	Out.Line("");

	Out.Line(&Hosted::TS::Export(&Hosted::TS::TypeAlias(
		"SurfaceEntry",

		"(typeof SURFACE_TABLE)[number]",
	)));

	Out.Line("");

	Out.Line(&Hosted::TS::Export(&Hosted::TS::TypeAlias(
		"SurfaceID",

		"SurfaceEntry[\"id\"]",
	)));

	Out.Line("");

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Const(
		"SURFACE_IDS",

		Some("readonly SurfaceID[]"),

		"SURFACE_TABLE.map((Row) => Row.id)",
	)));

	Out.Line("");

	Out.Line(
		"export const SURFACE_BY_ID: Readonly<Record<SurfaceID, SurfaceRow>> = Object.fromEntries(",
	);

	Out.Line("	SURFACE_TABLE.map((Row) => [Row.id, Row] as const),");

	Out.Line(") as Readonly<Record<SurfaceID, SurfaceRow>>;");

	Out.Line("");

	Out.Line(
		"export function FindSurface(ID: SurfaceID): SurfaceRow | undefined {",
	);

	Out.Line("	return SURFACE_BY_ID[ID];");

	Out.Line("}");

	Out.Finish()
}

/// Renders `Configuration/Generated/Module.ts`, the generated module index.
fn Module_Source(Emitted:&BBTreeSet<String>) -> String {

	let mut Out = Hosted::Text::Builder::New();

	Out.Line("");

	for File in Emitted.iter() {
		if File == "Module.ts" || !File.ends_with(".ts") {
			continue;
		}

		let Stem = File.strip_suffix(".ts").unwrap_or(File);

		Out.Line(&format!(
			"export * from {};",

			Hosted::TS::Quote(&format!("./{}.js", Stem))
		));
	}

	Out.Finish()
}

/// Renders the override scaffold README for `Name`.
fn Override_Readme(Name:&str) -> String {

	let mut Out = Hosted::Text::Builder::New();

	Out.Line(&format!("# {} Override", Name));

	Out.Line("");

	Out.Line(&format!(
		"Authored overrides for {}'s generated surface tree live here. They consume",

		Name
	));

	Out.Line(
		"the generated `SurfaceID`/`SurfaceRow` registry from `../Generated/SurfaceTable.js`",
	);

	Out.Line(
		"and wrap legacy hand tables until parity proves the generated table replaces them.",
	);

	Out.Line("");

	Out.Line(
		"Do not edit `Configuration/Generated/` by hand; regenerate with `Water Emit`.",
	);

	Out.Finish()
}

/// Renders the sorted manifest JSON for the emitted file list.
fn Manifest_Text(Files:&BBTreeSet<String>) -> String {

	let Value = serde_json::json!({ "files": Files });

	let mut Out = serde_json::to_string_pretty(&Value)
		.unwrap_or_else(|_| String::from("{}"));

	Out.push('\n');

	Out
}

/// Reads the previous manifest's relative paths; empty when absent/malformed.
fn Previous_Manifest(Path:&Path) -> BBTreeSet<String> {

	let Some(Text) = Hosted::File::Read_Optional(Path) else {
		return BBTreeSet::new();
	};

	let Ok(Value) = Tabular::JSON::Parse(&Text) else {
		return BBTreeSet::new();
	};

	Tabular::JSON::Strings(&Value, "files").into_iter().collect()
}

/// Whether `Relative` is a safe in-tree relative path (no escape or absolute).
fn Safe_Relative(Relative:&str) -> bool {

	!Relative.is_empty()

		&& !Relative.starts_with('/')

		&& Relative
			.split('/')
			.all(|Part| !Part.is_empty() && Part != "." && Part != "..")
}

/// Writes one Element's generated surface tree and returns the number of files
/// emitted.
pub fn Write_Element(
	Element:&Path,

	WaterDir:&Path,

	Name:&str,
) -> Result<usize, String> {

	let mut Rows = Read_Rows(WaterDir)?;

	let mut Tables = crate::Tables::Read(WaterDir)?;

	let Product_Tiles = crate::Gate::Product_Tiles(WaterDir)?;

	Rows.retain(|Row| Product_Tiles.contains(&Row.Surface));

	Tables.Retain_Product(&Product_Tiles);

	let mut Gate_Surfaces:Vec<String> =
		Rows.iter().map(|Row| Row.Surface.clone()).collect();

	Gate_Surfaces.extend(Tables.Surfaces());

	crate::Gate::Require(WaterDir, &Gate_Surfaces)?;

	let Generated = Element.join("Configuration").join("Generated");

	Hosted::File::Ensure(&Generated)?;

	let mut Emitted:BBTreeSet<String> = BBTreeSet::new();

	let mut Count = 0usize;

	crate::Write::Fn(
		&Generated.join("SurfaceTable.ts"),

		&Surface_Source(&Rows),
	)?;

	Emitted.insert("SurfaceTable.ts".into());

	Count += 1;

	Count += crate::Tables::Write(&Generated, &Tables, &mut Emitted)?;

	crate::Write::Fn(&Generated.join("Module.ts"), &Module_Source(&Emitted))?;

	Emitted.insert("Module.ts".into());

	Count += 1;

	let Override = Element.join("Configuration").join("Override");

	Hosted::File::Ensure(&Override)?;

	let Readme = Override.join("README.md");

	if !Readme.is_file() {
		crate::Write::Fn(&Readme, &Override_Readme(Name))?;

		Count += 1;
	}

	let ManifestPath = Generated.join(MANIFEST);

	let Previous = Previous_Manifest(&ManifestPath);

	for Stale in Previous.iter() {
		if Emitted.contains(Stale) || !Safe_Relative(Stale) {
			continue;
		}

		let _ = std::fs::remove_file(Generated.join(Stale));
	}

	crate::Write::Fn(&ManifestPath, &Manifest_Text(&Emitted))?;

	Ok(Count)
}
