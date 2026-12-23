//! # Emit::SurfaceTree: write one Element's typed TypeScript surface tree
//!
//! ## Contract
//!
//! - `Surfaces(<WaterDir>) -> Result<Vec<String>, String>`: the sorted unique
//!   exact `id` and canonical `surface` identities from
//!   `<WaterDir>/SurfaceTable.json` (dictionary aliases contribute both the
//!   exact product `id` and the canonical schema symbol).
//! - `Elements() -> &'static [&'static str]`: the sorted Element names that
//!   consume the shared TypeScript surface tree. The list is empty: `Wind`
//!   dropped its generated tree and no Element consumes one; `Emit::Fn` loops
//!   this list and skips absent dirs.
//! - `Write_Element(<Element>, <WaterDir>, <Name>) -> Result<usize, String>`
//!   reads `<WaterDir>/SurfaceTable.json` (the shared `Core::Surface::Table`
//!   identity rows) plus optional
//!   `<WaterDir>/{Policy,Shortcuts,UI,Protocol}.json` and writes
//!   `<Element>/Configuration/Generated/SurfaceTable.ts`, `Module.ts` and the
//!   present typed tables `Policy.ts`/`Shortcuts.ts`/`UI.ts`/ `Protocol.ts`,
//!   returning the number of generated files emitted.
//! - `MUST` emit `SurfaceTable.ts` with the product-filtered shared rows, a
//!   `SurfaceRow` interface, a literal `SurfaceID` union derived from the rows,
//!   `SURFACE_IDS`, a `SURFACE_BY_ID` registry and `FindSurface` by patching
//!   the authored `SurfaceTable.ts` skeleton through the TypeScript machine:
//!   OXC parses the skeleton, replaces only the `SURFACE_TABLE` initialiser
//!   with a typed `Model::Value`, renders it through OXC codegen and typechecks
//!   the result with tsrs.
//! - `MUST` emit the present typed tables from `Emit::Tables` and re-export
//!   every emitted module from `Module.ts` in sorted order through a TypeScript
//!   `Model::Module` (authored re-export text sections) parsed and typechecked
//!   by the machine.
//! - `MUST` scaffold `<Element>/Configuration/Override/README.md` when the
//!   override root has no README; authored override files are never
//!   overwritten.
//! - `MUST` write a sorted `.Water_Emit.json` manifest and remove stale files
//!   recorded in the previous manifest while preserving non-manifest files.
//! - `MUST` filter the `SurfaceTable.json` rows and optional policy/shortcut
//!   table rows to the `ProductTile` set from `RouteState.json`: a row is
//!   retained when its exact `id` or canonical `surface` is a `ProductTile`
//!   (dictionary aliases keep their exact product `id` while their `surface`
//!   names the canonical schema symbol), then gate each retained row's product
//!   identity and every table surface against `RouteState.json`
//!   (`Gate::Require`) before any file is written.
//! - Refuses a missing/malformed `SurfaceTable.json`, a duplicate row ID, a
//!   non-schema surface row shape, a non-callable/non-field kind, or a
//!   malformed optional table artifact (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Optional typed tables are emitted only when their source JSON exists; an
//!   absent source leaves no table and stale cleanup removes a previous copy.
//! - Alias rows are retained by their exact product `id` even though their
//!   canonical `surface` names a schema symbol that is not itself a
//!   `ProductTile`.
//! - The TypeScript machine parses, renders and typechecks each generated
//!   module; `Module.ts` re-export statements stay authored text sections
//!   because the model has no re-export node.
//! - The Element's own `tsconfig.check` still verifies the generated tree.
//!
//! Because: no Element consumes a generated shared TypeScript surface tree at
//! HEAD. `Wind` dropped its target (its tracked reader is
//! `Source/Configuration/{Route,RouteCatalog}.ts`), and `Sky` resolves its
//! workbench surface locally. `Write_Element` remains available for a future
//! consumer and for the contract tests that call it directly.

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::Value;
use Syntactic::TypeScript::Machine;

/// Manifest file recording the relative paths this generator emitted.
const MANIFEST:&str = ".Water_Emit.json";

/// Authored `SurfaceTable.ts` skeleton the TypeScript machine patches;
/// `include_str!` tracks it so cargo rebuilds when it changes.
const SurfaceTable_Skeleton:&str = include_str!("SurfaceTable.ts");

/// Sorted Element names that consume the shared TypeScript surface tree.
///
/// Empty at HEAD: `Wind` dropped its `Configuration/Generated` target (dead
/// output removed from `Water Emit`), so `Emit::Fn` emits no per-Element
/// shared TS tree. `Write_Element` stays as the explicit generator for callers
/// and tests.
pub fn Elements() -> &'static [&'static str] { &[] }

/// Returns the sorted unique exact `id` and canonical `surface` identities
/// from `<WaterDir>/SurfaceTable.json`.
///
/// # Errors
///
/// Returns `SurfaceTable_Missing` or `SurfaceTable_Invalid` when the shared
/// table is absent or malformed.
pub fn Surfaces(WaterDir:&Path) -> Result<Vec<String>, String> {
	let Rows = Read_Rows(WaterDir)?;

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	for Row in Rows {
		Out.insert(Row.ID);

		Out.insert(Row.Surface);
	}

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

	let Text = Hosted::File::Read::Fn(&Path)
		.map_err(|_| format!("SurfaceTable_Missing:{}", Path.display()))?;

	let Value = Hosted::JSON::Parse::Fn(&Text)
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

/// Composes one shared surface row as a typed inline object value.
fn Row_Value(Row:&Row) -> Syntactic::TypeScript::Model::Value {
	use Syntactic::TypeScript::Model::Value;

	Value::InlineObject(vec![
		("declared".to_string(), Value::Bool(Row.Declared)),
		("id".to_string(), Value::String(Row.ID.clone())),
		("kind".to_string(), Value::String(Row.Kind.clone())),
		("name".to_string(), Value::String(Row.Name.clone())),
		("namespace".to_string(), Value::String(Row.Namespace.clone())),
		("observed".to_string(), Value::Bool(Row.Observed)),
		("surface".to_string(), Value::String(Row.Surface.clone())),
	])
}

/// Renders `Configuration/Generated/SurfaceTable.ts` through the TypeScript
/// machine.
fn Surface_Source(Rows:&[Row]) -> Result<String, String> {
	use Syntactic::TypeScript::Model::{Type, Value};

	let RowItems:Vec<Value> = Rows.iter().map(Row_Value).collect();

	let Table = Value::Satisfies(
		Box::new(Value::AsConst(Box::new(Value::Array(RowItems)))),
		Type::ReadonlyArray(Box::new(Type::Named("SurfaceRow".to_string()))),
	);

	let Patches:[(String, Value); 1] = [("SURFACE_TABLE".to_string(), Table)];

	Machine::Run(SurfaceTable_Skeleton, &Patches)
		.map_err(|Error| format!("SurfaceTable.ts:{}", Error))
}

/// Renders `Configuration/Generated/Module.ts`, the generated module index,
/// through the TypeScript machine.
fn Module_Source(
	Emitted:&BBTreeSet<String>,

	At:&Path,
) -> Result<String, String> {
	use Syntactic::TypeScript::Model::{Module, Section};

	let Sections:Vec<Section> = Emitted
		.iter()
		.filter(|File| *File != "Module.ts" && File.ends_with(".ts"))
		.map(|File| {
			let Stem = File.strip_suffix(".ts").unwrap_or(File.as_str());

			Section::Text(format!("export * from \"./{Stem}.js\";\n"))
		})
		.collect();

	Machine::Module_At(&Module { Sections }, At)
		.map_err(|Error| format!("Module.ts:{}", Error))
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

	// A shared identity row is product-relevant when its exact `id` or its
	// canonical `surface` is a `ProductTile`. Dictionary aliases carry the
	// exact product `id` and a canonical schema `surface`, so filtering on
	// `surface` alone would drop them.
	Rows.retain(|Row| {
		Product_Tiles.contains(&Row.ID) || Product_Tiles.contains(&Row.Surface)
	});

	Tables.Retain_Product(&Product_Tiles);

	let mut Gate_Surfaces:Vec<String> = Rows
		.iter()
		.map(|Row| {
			if Product_Tiles.contains(&Row.ID) {
				Row.ID.clone()
			} else {
				Row.Surface.clone()
			}
		})
		.collect();

	Gate_Surfaces.extend(Tables.Surfaces());

	crate::Gate::Require(WaterDir, &Gate_Surfaces)?;

	let Generated = Element.join("Configuration").join("Generated");

	Hosted::File::Ensure::Fn(&Generated)?;

	let mut Emitted:BBTreeSet<String> = BBTreeSet::new();

	let mut Count = 0usize;

	crate::Write::Fn(
		&Generated.join("SurfaceTable.ts"),
		&Surface_Source(&Rows)?,
	)?;

	Emitted.insert("SurfaceTable.ts".into());

	Count += 1;

	Count += crate::Tables::Write(&Generated, &Tables, &mut Emitted)?;

	crate::Write::Fn(
		&Generated.join("Module.ts"),
		&Module_Source(&Emitted, &Generated.join("Module.ts"))?,
	)?;

	Emitted.insert("Module.ts".into());

	Count += 1;

	let Override = Element.join("Configuration").join("Override");

	Hosted::File::Ensure::Fn(&Override)?;

	let Readme = Override.join("README.md");

	if !Readme.is_file() {
		crate::Write::Fn(&Readme, &Override_Readme(Name))?;

		Count += 1;
	}

	crate::Emit::Write_Manifest(&Generated, &Emitted)?;

	Ok(Count)
}
