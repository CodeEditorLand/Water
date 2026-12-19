//! # WaterReverse::Reverse: observed-to-schema normalization and Mountain stubs
//!
//! ## What this is
//!
//! The reverse pass over a Water directory: reads `<WaterDir>/schema.json`,
//! `<WaterDir>/dictionary.json` surfaces, the drained events
//! (`<WaterDir>/Harness/events.json`, else `<WaterDir>/events.json`) and
//! `<WaterDir>/maps/Mountain.json`, normalizes every observed `Port` 1:1
//! against schema declared names first and dictionary-only surfaces second,
//! and writes `<WaterDir>/reverse.json` with counts, `observed`, `unmatched`,
//! `declared_only`, `dictionary_only`, `aliases` and `artifacts`. Dictionary
//! surfaces whose final `/` segment names a schema callable method (for
//! example `VSCodeAPI/languages/registerHoverProvider` for
//! `registerHoverProvider`) are aliases of that method, not separate declared
//! surfaces: they are excluded from the declared union and reported separately
//! as `aliases`.
//!
//! Per-surface status is one of:
//!
//! - `observed`: the surface was observed in events and is a declared surface.
//! - `emitted`: the surface appears in an exact `maps/Mountain.json` row and is
//!   declared, but was not observed.
//! - `declared_only`: declared in the schema, neither observed nor emitted.
//! - `unmatched`: an observed `Port` that names no declared surface (gap row;
//!   the raw port is kept verbatim).
//! - `aliases`: dictionary surfaces that alias a schema callable method (final
//!   `/` segment equal to the method name); counted and listed separately, not
//!   part of `declared`/`dictionary_only`.
//!
//! Schema artifact statuses are schema-scoped: `observed`, `emitted` and
//! `declared_only` only count schema-declared surfaces. Dictionary-only
//! observed surfaces are counted separately (`dictionary_observed`) while
//! `observed` remains the total normalized union.
//!
//! Every declared schema surface gets a Mountain-side stub under
//! `<WaterDir>/Reverse/Mountain/Generated/<surface>.rs`: a trait and impl keyed
//! by the exact surface name, emitted with `quote`/`proc-macro2` and formatted
//! with `prettyplease`, plus `Module.rs` (module index) and `Matrix.rs`
//! (`(surface, status)` table). The generated directory is cleared before
//! writing so stale stubs never survive a rename. Dictionary-only surfaces are
//! declared for normalization but get no stub; they are listed under
//! `dictionary_only`.
//!
//! Normalization is exact: a `Port` equals a declared surface verbatim, or its
//! final `/`-separated segment does
//! (`VSCodeAPI/languages/registerHoverProvider` normalizes to
//! `registerHoverProvider`). No case folding, token overlap or fuzzy matching.
//!
//! ## What it refuses
//!
//! - A missing or malformed `schema.json`, a missing or malformed
//!   `dictionary.json` (`Dictionary_Missing`), a missing map (`Map_Missing`), a
//!   missing events file (`Events_Missing`) or malformed JSON: returned as
//!   `Err` naming the path.
//! - An event row without a string `Port`, or with an empty one: `Err`.
//! - Any emitted identifier absent from the union of schema symbols and
//!   dictionary surfaces, or not a valid Rust identifier: the naming gate
//!   returns `Err` listing every violation (`Naming gate refused: ...`).

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use proc_macro2::TokenStream;
use quote::quote;
use serde_json::{Value, json};
use WaterSchema::Schema::Model;

/// Generated artifact directory relative to `WaterDir`.
pub const GENERATED:&str = "Reverse/Mountain/Generated";

/// Runs the reverse pass, writes `<WaterDir>/reverse.json` and the Mountain
/// stubs, and returns the written JSON value.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {
	let Model = Load_Schema(WaterDir)?;

	let Dictionary = Load_Dictionary(WaterDir)?;

	let Schema_Declared = Declared(&Model);

	let Aliases = Aliases_Of(&Model, &Dictionary);

	let Dictionary_Distinct:BTreeSet<String> = Dictionary
		.iter()
		.filter(|Item| !Aliases.contains(*Item))
		.cloned()
		.collect();

	let Declared = Union_Declared(&Model, &Dictionary);

	let Emitted = Emitted_Of(WaterDir, &Schema_Declared, &Dictionary_Distinct)?;

	let (Observed, Unmatched) =
		Observed_Of(WaterDir, &Schema_Declared, &Dictionary_Distinct)?;

	// Schema statuses stay schema-scoped: schema-first normalization maps
	// full-path ports onto schema symbols, so every schema-declared surface is
	// observed, emitted or declared-only. Dictionary-only observed surfaces are
	// counted separately and never become artifacts.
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

	let Schema_Emitted:BTreeSet<String> = Emitted
		.iter()
		.filter(|Item| Schema_Declared.contains(*Item))
		.cloned()
		.collect();

	let Declared_Only:BTreeSet<String> = Schema_Declared
		.iter()
		.filter(|Item| {
			!Schema_Observed.contains(*Item) && !Schema_Emitted.contains(*Item)
		})
		.cloned()
		.collect();

	let Dictionary_Only:BTreeSet<String> = Declared
		.iter()
		.filter(|Item| !Schema_Declared.contains(*Item))
		.cloned()
		.collect();

	let Artifacts:BTreeSet<String> = Schema_Declared.clone();

	Gate(&Artifacts, &Model, &Dictionary)?;

	let Paths = Write_Artifacts(
		WaterDir,
		&Artifacts,
		&Schema_Observed,
		&Schema_Emitted,
	)?;

	let Value = json!({
		"aliases": Aliases.iter().collect::<Vec<&String>>(),
		"artifacts": Paths,
		"counts": {
			"aliases": Aliases.len(),
			"artifacts": Paths.len(),
			"declared": Declared.len(),
			"declared_only": Declared_Only.len(),
			"dictionary_observed": Dictionary_Observed.len(),
			"dictionary_only": Dictionary_Only.len(),
			"emitted": Emitted.len(),
			"observed": Observed.len(),
			"schema_observed": Schema_Observed.len(),
			"unmatched": Unmatched.len(),
		},
		"declared_only": Declared_Only.iter().collect::<Vec<&String>>(),
		"dictionary_only": Dictionary_Only.iter().collect::<Vec<&String>>(),
		"observed": Observed.iter().collect::<Vec<&String>>(),
		"unmatched": Unmatched.iter().collect::<Vec<&String>>(),
	});

	crate::JSON::Write(&WaterDir.join("reverse.json"), &Value)?;

	Ok(Value)
}

/// Reads `<WaterDir>/schema.json` into the typed schema model.
fn Load_Schema(WaterDir:&Path) -> Result<Model, String> {
	let Path = WaterDir.join("schema.json");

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

/// Declared surfaces: exact interface field names, interface method names and
/// namespace method names (the same set `WaterCoverage` calls `declared`).
pub fn Declared(Model:&Model) -> BTreeSet<String> {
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

/// Schema callable method names: interface methods and namespace methods
/// (interface fields are registry slots, not callable surfaces).
pub fn Callable(Model:&Model) -> BTreeSet<String> {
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

/// Dictionary surfaces that alias a schema callable method: a dictionary
/// surface with a `/` whose final `/`-separated segment names a schema callable
/// method is the same surface as that method, not a separate declaration.
pub fn Aliases_Of(
	Model:&Model,
	Dictionary:&BTreeSet<String>,
) -> BTreeSet<String> {
	let Schema = Callable(Model);

	Dictionary
		.iter()
		.filter(|Name| {
			match Name.rsplit_once('/') {
				Some((_, Last)) => Schema.contains(Last),

				None => false,
			}
		})
		.cloned()
		.collect()
}

/// Declared surfaces for normalization: exact schema declared names union the
/// exact `dictionary.json` surfaces, deduplicated and sorted. Dictionary
/// surfaces aliasing a schema callable method are excluded (they normalize to
/// the schema method anyway).
pub fn Union_Declared(
	Model:&Model,
	Dictionary:&BTreeSet<String>,
) -> BTreeSet<String> {
	let Aliases = Aliases_Of(Model, Dictionary);

	let mut Out = Declared(Model);

	Out.extend(
		Dictionary.iter().filter(|Name| !Aliases.contains(*Name)).cloned(),
	);

	Out
}

/// Every exact name declared in the schema: the declared surfaces plus
/// interface names and method targets.
pub fn Symbols(Model:&Model) -> BTreeSet<String> {
	let mut Out = Declared(Model);

	for Interface in Model.Interfaces.iter() {
		Insert(&mut Out, &Interface.Name);

		for Method in Interface.Methods.iter() {
			for Target in Method.Targets.iter() {
				Insert(&mut Out, Target);
			}
		}
	}

	for Method in Model.Methods.iter() {
		for Target in Method.Targets.iter() {
			Insert(&mut Out, Target);
		}
	}

	Out
}

/// Normalizes one observed `Port` 1:1 to an exact declared surface: the whole
/// port when it is declared, otherwise its final `/`-separated segment when
/// that is declared. Returns `None` otherwise (gap row).
pub fn Normalize(Port:&str, Symbols:&BTreeSet<String>) -> Option<String> {
	if Symbols.contains(Port) {
		return Some(Port.to_string());
	}

	let Last = Port.rsplit('/').next()?;

	if Last != Port && Symbols.contains(Last) {
		return Some(Last.to_string());
	}

	None
}

/// Normalizes one observed `Port` preferring schema-declared symbols over
/// dictionary-only surfaces: an exact schema symbol or final `/` segment equal
/// to a schema symbol wins, then the same match against dictionary surfaces.
/// Returns `None` otherwise (gap row).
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

/// Per-surface status: observed wins over emitted; a declared surface in
/// neither set is declared-only.
pub fn Status_Of(
	Surface:&str,

	Observed:&BTreeSet<String>,

	Emitted:&BTreeSet<String>,
) -> &'static str {
	if Observed.contains(Surface) {
		"observed"
	} else if Emitted.contains(Surface) {
		"emitted"
	} else {
		"declared_only"
	}
}

/// Naming gate: every emitted identifier must be an exact schema symbol or
/// dictionary surface and a valid Rust identifier. Returns `Err` listing every
/// violation.
pub fn Gate(
	Surfaces:&BTreeSet<String>,

	Model:&Model,

	Dictionary:&BTreeSet<String>,
) -> Result<(), String> {
	let Symbols = Symbols(Model);

	let mut Violations:Vec<String> = Vec::new();

	for Surface in Surfaces.iter() {
		if !Symbols.contains(Surface) && !Dictionary.contains(Surface) {
			Violations.push(format!(
				"identifier `{Surface}` is not a declared surface"
			));
		} else if !Ident_Valid(Surface) {
			Violations.push(format!(
				"identifier `{Surface}` is not a valid Rust identifier"
			));
		}
	}

	if Violations.is_empty() {
		Ok(())
	} else {
		Err(format!("Naming gate refused: {}", Violations.join("; ")))
	}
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

/// Observed normalized surfaces and raw unmatched ports from the events file.
fn Observed_Of(
	WaterDir:&Path,

	Schema:&BTreeSet<String>,

	Dictionary:&BTreeSet<String>,
) -> Result<(BTreeSet<String>, BTreeSet<String>), String> {
	let Path = Events_Path(WaterDir)?;

	let Text = crate::File::Read(&Path)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Value = crate::JSON::Parse(&Text)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Rows = Event_Rows(&Path, &Value)?;

	let mut Observed:BTreeSet<String> = BTreeSet::new();

	let mut Unmatched:BTreeSet<String> = BTreeSet::new();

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

		match Normalize_Preferred(Port, Schema, Dictionary) {
			Some(Name) => {
				Observed.insert(Name);
			},

			None => {
				Unmatched.insert(Port.to_string());
			},
		}
	}

	Ok((Observed, Unmatched))
}

/// Emitted surfaces from exact `maps/Mountain.json` rows (`surface`,
/// `candidate`, `tile`). Fuzzy/none rows are gap rows and are not emitted.
fn Emitted_Of(
	WaterDir:&Path,

	Schema:&BTreeSet<String>,

	Dictionary:&BTreeSet<String>,
) -> Result<BTreeSet<String>, String> {
	let Path = WaterDir.join("maps").join("Mountain.json");

	let Text = crate::File::Read(&Path)
		.map_err(|_| format!("Map_Missing: {}", Path.display()))?;

	let Map = crate::JSON::Parse(&Text)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Rows = Map
		.get("files")
		.and_then(|Item| Item.as_array())
		.ok_or_else(|| format!("{}: missing `files` array", Path.display()))?;

	let mut Out:BTreeSet<String> = BTreeSet::new();

	for Row in Rows.iter() {
		let Kind =
			Row.get("match").and_then(|Item| Item.as_str()).unwrap_or("none");

		if Kind != "exact" {
			continue;
		}

		for Key in ["surface", "candidate", "tile"] {
			if let Some(Name) = Row.get(Key).and_then(|Item| Item.as_str()) {
				if let Some(Symbol) =
					Normalize_Preferred(Name, Schema, Dictionary)
				{
					Out.insert(Symbol);
				}
			}
		}
	}

	Ok(Out)
}

/// Writes every declared surface stub plus `Module.rs` and `Matrix.rs`, and
/// returns their paths relative to `WaterDir` in deterministic order.
fn Write_Artifacts(
	WaterDir:&Path,

	Artifacts:&BTreeSet<String>,

	Observed:&BTreeSet<String>,

	Emitted:&BTreeSet<String>,
) -> Result<Vec<String>, String> {
	let Out = WaterDir.join("Reverse").join("Mountain").join("Generated");

	// This directory is owned by the generator: drop previous outputs first so
	// a renamed surface cannot leave a stale stub behind.
	crate::File::Clear(&Out)?;

	let mut Paths:Vec<String> = Vec::new();

	let mut Modules:Vec<TokenStream> = Vec::new();

	let mut Rows:Vec<TokenStream> = Vec::new();

	for Surface in Artifacts.iter() {
		let Status = Status_Of(Surface, Observed, Emitted);

		let Body = Surface_Source(Surface, Status)?;

		crate::File::Write(&Out.join(format!("{Surface}.rs")), &Body)?;

		Paths.push(format!("{GENERATED}/{Surface}.rs"));

		let Module = crate::Code::Ident(Surface);

		let Relative = format!("{Surface}.rs");

		Modules.push(quote! {
			#[allow(non_snake_case)]
			#[path = #Relative]
			pub mod #Module;
		});

		Rows.push(quote! { (#Surface, #Status) });
	}

	let Module_Source = Render(
		quote! {
			/// Shared Mountain-side stub target implemented by every surface
			/// trait.
			pub struct Surface;

			#(#Modules)*
		},
		"//! # Reverse::Mountain::Generated::Module\n//! Generated by Water \
		 (Reverse::Fn); do not edit.",
	)?;

	crate::File::Write(&Out.join("Module.rs"), &Module_Source)?;

	Paths.push(format!("{GENERATED}/Module.rs"));

	let Matrix_Source = Render(
		quote! {
			/// Surface status table: `(surface, status)`.
			pub const MATRIX:&[(&str, &str)] = &[#(#Rows),*];
		},
		"//! # Reverse::Mountain::Generated::Matrix\n//! Generated by Water \
		 (Reverse::Fn); do not edit.",
	)?;

	crate::File::Write(&Out.join("Matrix.rs"), &Matrix_Source)?;

	Paths.push(format!("{GENERATED}/Matrix.rs"));

	Paths.sort();

	Ok(Paths)
}

/// One surface stub: `SURFACE`/`STATUS` consts, a trait named by the exact
/// surface name, and its impl for the shared `Surface` marker.
fn Surface_Source(Surface:&str, Status:&str) -> Result<String, String> {
	let Trait = crate::Code::Ident(Surface);

	let Tokens = quote! {
		/// Exact schema surface name.
		pub const SURFACE:&str = #Surface;

		/// Reverse status (`observed`, `emitted` or `declared_only`).
		pub const STATUS:&str = #Status;

		/// Mountain-side stub trait keyed by the exact surface name.
		#[allow(non_camel_case_types)]
		pub trait #Trait {
			/// Exact schema surface name.
			fn surface(&self) -> &'static str {
				SURFACE
			}
		}

		impl #Trait for super::Surface {}
	};

	Render(
		Tokens,
		&format!(
			"//! # {Surface}\n//! Generated by Water (Reverse::Fn); do not \
			 edit."
		),
	)
}

/// Parses generated tokens with `syn` and formats them with `prettyplease`
/// under a header comment.
fn Render(Tokens:TokenStream, Header:&str) -> Result<String, String> {
	let File = syn::parse2::<syn::File>(Tokens).map_err(|Error| {
		format!("Reverse refused: generated source is not valid Rust: {Error}")
	})?;

	let Body = prettyplease::unparse(&File);

	Ok(format!("{Header}\n\n{Body}"))
}

/// Whether `Name` can be passed to `proc_macro2::Ident::new` without a panic.
fn Ident_Valid(Name:&str) -> bool {
	let mut Chars = Name.chars();

	match Chars.next() {
		Some(First) => {
			(First.is_ascii_alphabetic() || First == '_')
				&& Chars.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
		},

		None => false,
	}
}

/// Inserts a non-empty exact name verbatim.
fn Insert(Set:&mut BTreeSet<String>, Name:&str) {
	if !Name.is_empty() {
		Set.insert(Name.to_string());
	}
}
