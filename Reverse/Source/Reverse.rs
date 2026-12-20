//! # Reverse::Reverse: observed-to-schema normalization and Mountain stubs
//!
//! ## Contract
//!
//! - `Fn(<WaterDir>) -> Result<Value, String>`: reads `<WaterDir>/Schema.json`,
//!   `<WaterDir>/Dictionary.json` surfaces, the drained events
//!   (`<WaterDir>/Harness/Events.json`, else `<WaterDir>/Events.json`) and
//!   `<WaterDir>/Map/Mountain.json`; normalizes every observed `Port` 1:1
//!   against schema declared names first and dictionary-only surfaces second;
//!   writes `<WaterDir>/Reverse.json`; writes one Mountain stub per declared
//!   schema surface under `<WaterDir>/Reverse/Mountain/Generated/`; returns the
//!   written JSON value.
//! - `MUST` normalize exactly: a `Port` equals a declared surface verbatim, or
//!   its final `/`-separated segment does
//!   (`VSCodeAPI/languages/registerHoverProvider` normalizes to
//!   `registerHoverProvider`); no case folding, token overlap or fuzzy
//!   matching.
//! - `MUST` exclude dictionary surfaces whose final `/` segment names a schema
//!   callable method from the declared union and report them separately as
//!   `aliases`.
//! - `MUST` write `Reverse.json` with exactly the keys `aliases`, `artifacts`,
//!   `counts`, `declared_only`, `dictionary_only`, `observed` and `unmatched`.
//! - `MUST` clear `Reverse/Mountain/Generated` before writing so stale stubs
//!   never survive a rename.
//! - `MUST` emit each stub with `quote`/`proc-macro2` and format it with
//!   `prettyplease`: `SURFACE` and `STATUS` consts, a trait named by the exact
//!   surface name, and its impl for the shared `Surface` marker; plus
//!   `Module.rs` (module index) and `Matrix.rs` (`(surface, status)` table).
//! - Refuses a missing or malformed `Schema.json` (mechanism: `Result` naming
//!   the path).
//! - Refuses a missing, empty or malformed `Dictionary.json` (mechanism:
//!   `Result` with `Dictionary_Missing` or the path).
//! - Refuses a missing map (`Map_Missing`), a map without a `files` array, or a
//!   missing events file (`Events_Missing`) (mechanism: `Result` naming the
//!   path).
//! - Refuses an event row without a string `Port` or with an empty one, and an
//!   events file that is not an array of rows (mechanism: `Result` naming the
//!   event index or path).
//! - Refuses any emitted identifier absent from the schema symbols or
//!   dictionary surfaces, or not a valid Rust identifier (mechanism: `Result`
//!   listing every violation, `Naming gate refused: ...`).
//! - Refuses generated source that does not parse as Rust (mechanism: `Result`
//!   from `Render`).
//!
//! ## Limits
//!
//! - Dictionary-only surfaces are declared for normalization but get no stub;
//!   they are listed under `dictionary_only`.
//! - Per-surface stub status (`observed`, `emitted`, `declared_only`) is
//!   schema-scoped and prefers `observed` over `emitted`.
//! - `counts.observed` and `counts.emitted` count the normalized union;
//!   `counts.schema_observed`, `counts.dictionary_observed` and
//!   `counts.declared_only` break it down by scope.
//! - Fuzzy and `none` map rows are gap rows and are not emitted.
//! - Unmatched observed ports are kept verbatim under `unmatched` and never
//!   become artifacts.
//! - Stub traits and modules are named by the exact surface name, so a surface
//!   that is not a valid Rust identifier is refused rather than escaped.

use std::{collections::BTreeSet, path::Path};

use proc_macro2::TokenStream;
use quote::quote;
use serde_json::{Value, json};

/// Generated artifact directory relative to `WaterDir`.
pub const GENERATED:&str = "Reverse/Mountain/Generated";

/// Runs the reverse pass, writes `<WaterDir>/Reverse.json` and the Mountain
/// stubs, and returns the written JSON value.
///
/// # Errors
///
/// Returns an `Err` naming the path when the schema, dictionary, map or events
/// input is missing or malformed, when an event row lacks a non-empty string
/// `Port`, when the naming gate refuses an identifier, or when generated
/// source does not parse as Rust.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {
	let Model = Core::Input::Schema::Fn(WaterDir)?;

	let Dictionary = Core::Input::Dictionary::Fn(WaterDir)?;

	let Schema_Declared = crate::Identity::Declared::Fn(&Model);

	let Aliases = crate::Identity::Aliases::Fn(&Model, &Dictionary);

	let Dictionary_Distinct:BTreeSet<String> = Dictionary
		.iter()
		.filter(|Item| !Aliases.contains(*Item))
		.cloned()
		.collect();

	let Declared = crate::Identity::Union::Fn(&Model, &Dictionary);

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

	crate::Identity::Gate::Fn(&Artifacts, &Model, &Dictionary)?;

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

	Hosted::JSON::Write(&WaterDir.join("Reverse.json"), &Value)?;

	Ok(Value)
}

/// Observed normalized surfaces and raw unmatched ports from the events file.
fn Observed_Of(
	WaterDir:&Path,

	Schema:&BTreeSet<String>,

	Dictionary:&BTreeSet<String>,
) -> Result<(BTreeSet<String>, BTreeSet<String>), String> {
	let Path = Core::Input::Events::Fn(WaterDir)?;

	let Text = Hosted::File::Read(&Path)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Value = Hosted::JSON::Parse(&Text)
		.map_err(|Error| format!("{}: {}", Path.display(), Error))?;

	let Rows = Core::Input::Rows::Fn(&Path, &Value)?;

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

		match crate::Identity::Preferred::Fn(Port, Schema, Dictionary) {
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

/// Emitted surfaces from exact `Map/Mountain.json` rows (`surface`,
/// `candidate`, `tile`). Fuzzy/none rows are gap rows and are not emitted.
fn Emitted_Of(
	WaterDir:&Path,

	Schema:&BTreeSet<String>,

	Dictionary:&BTreeSet<String>,
) -> Result<BTreeSet<String>, String> {
	let Path = WaterDir.join("Map").join("Mountain.json");

	let Map = Hosted::Map::Read(&Path).map_err(|Error| {
		match &Error {
			Hosted::Map::Error::Read(_) => {
				format!("Map_Missing: {}", Path.display())
			},

			_ => format!("{}: {}", Path.display(), Error.Message()),
		}
	})?;

	let Rows = Hosted::Map::Rows(&Map)
		.ok_or_else(|| format!("{}: missing `files` array", Path.display()))?;

	let mut Out:BTreeSet<String> = BTreeSet::new();

	for Row in Hosted::Map::Exact(Rows) {
		for Name in Hosted::Map::Fields(Row) {
			if let Some(Symbol) =
				crate::Identity::Preferred::Fn(Name, Schema, Dictionary)
			{
				Out.insert(Symbol);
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
	Hosted::File::Clear(&Out)?;

	let mut Paths:Vec<String> = Vec::new();

	let mut Modules:Vec<TokenStream> = Vec::new();

	let mut Rows:Vec<TokenStream> = Vec::new();

	for Surface in Artifacts.iter() {
		let Status = crate::Identity::Status::Fn(Surface, Observed, Emitted);

		let Body = Surface_Source(Surface, Status)?;

		Eliminate::Emit::Fn(
			&Out.join(format!("{Surface}.rs")),
			&Body,
			&Eliminate::Options::Struct::Default(),
		)
		.map_err(|Each| Each.to_string())?;

		Paths.push(format!("{GENERATED}/{Surface}.rs"));

		let Module = Hosted::Code::Ident(Surface);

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
		&format!(
			"//! # Reverse::Mountain::Generated::Module\n{}",
			Hosted::Provenance::DocWith("Water", "Reverse::Fn")
		),
	)?;

	Eliminate::Emit::Fn(
		&Out.join("Module.rs"),
		&Module_Source,
		&Eliminate::Options::Struct::Default(),
	)
	.map_err(|Each| Each.to_string())?;

	Paths.push(format!("{GENERATED}/Module.rs"));

	let Matrix_Source = Render(
		quote! {
			/// Surface status table: `(surface, status)`.
			pub const MATRIX:&[(&str, &str)] = &[#(#Rows),*];
		},
		&format!(
			"//! # Reverse::Mountain::Generated::Matrix\n{}",
			Hosted::Provenance::DocWith("Water", "Reverse::Fn")
		),
	)?;

	Eliminate::Emit::Fn(
		&Out.join("Matrix.rs"),
		&Matrix_Source,
		&Eliminate::Options::Struct::Default(),
	)
	.map_err(|Each| Each.to_string())?;

	Paths.push(format!("{GENERATED}/Matrix.rs"));

	Paths.sort();

	Ok(Paths)
}

/// One surface stub: `SURFACE`/`STATUS` consts, a trait named by the exact
/// surface name, and its impl for the shared `Surface` marker.
fn Surface_Source(Surface:&str, Status:&str) -> Result<String, String> {
	let Trait = Hosted::Code::Ident(Surface);

	let Tokens = quote! {
		/// Exact schema surface name.
		pub const SURFACE:&str = #Surface;

		/// Reverse status (`observed`, `emitted` or `declared_only`).
		pub const STATUS:&str = #Status;

		/// Mountain-side stub trait keyed by the exact surface name.
		#[allow(non_camel_case_types)]
		pub trait #Trait {
			/// Exact schema surface name.
			fn Surface(&self) -> &'static str {
				SURFACE
			}
		}

		impl #Trait for super::Surface {}
	};

	Render(
		Tokens,
		&format!(
			"//! # {Surface}\n{}",
			Hosted::Provenance::DocWith("Water", "Reverse::Fn"),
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
fn Ident_Valid(Name:&str) -> bool { Core::Surface::Ident_Valid(Name) }

/// Inserts a non-empty exact name verbatim.
fn Insert(Set:&mut BTreeSet<String>, Name:&str) {
	if !Name.is_empty() {
		Set.insert(Name.to_string());
	}
}
