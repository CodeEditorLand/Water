//! # Core::Surface::Table: generate the shared Rust + TypeScript identity table
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<usize, String>` reads `<WaterDir>/Schema.json` and
//!   `<WaterDir>/Dictionary.json`, unions every observed surface from
//!   `Hosted::Coverage::ObservedIn::Fn` (`<WaterDir>/Coverage.json`, else
//!   `<WaterDir>/Target/Coverage.json`) into the candidate dictionary, drops
//!   non-canonical bare names (`Hosted::Coverage::Canonical::Fn`), and writes
//!   `<WaterDir>/SurfaceTable.json`, `<WaterDir>/SurfaceTable.rs` and
//!   `<WaterDir>/SurfaceTable.ts` from one `Rows::Fn` call, returning the row
//!   count.
//! - The JSON `surfaces` array, the Rust `SURFACE_TABLE` const and the
//!   TypeScript `SURFACE_TABLE` const carry identical `id`/`surface`/`kind`/
//!   `namespace`/`name`/`declared`/`observed` values in sorted `id` order; the
//!   TypeScript table is rendered through the sibling `SurfaceTable.ts`
//!   template compiled by `Compile::Template!`.
//! - `MUST` refuse a missing or malformed schema or dictionary, malformed
//!   coverage, or an unwritable output directory (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Writes data tables only; consumers own lookup, gate and join behaviour.

use std::path::Path;

use serde_json::json;
use Schema::Schema::Model;

use crate::Surface::Rows;

/// Tracks the SurfaceTable.ts template so cargo rebuilds when it changes.
const _Template_Source:&str = include_str!("SurfaceTable.ts");

/// Compiled `SurfaceTable.ts` template (Rest, build time).
const Template:&str = Compile::Template!("Source/Surface/SurfaceTable.ts");

/// Writes the shared Rust, TypeScript and JSON identity table into `WaterDir`.
pub fn Fn(WaterDir:&Path) -> Result<usize, String> {
	let SchemaPath = WaterDir.join("Schema.json");

	let SchemaText = Hosted::File::Read::Fn(&SchemaPath)
		.map_err(|Error| format!("{}: {Error}", SchemaPath.display()))?;

	let Model:Model = serde_json::from_value(
		Hosted::JSON::Parse::Fn(&SchemaText)
			.map_err(|Error| format!("{}: {Error}", SchemaPath.display()))?,
	)
	.map_err(|Error| format!("{}: {Error}", SchemaPath.display()))?;

	let DictionaryPath = WaterDir.join("Dictionary.json");

	let mut Dictionary = Hosted::Dictionary::ReadChecked::Fn(&DictionaryPath)
		.map_err(|Error| {
			format!("{}: {}", DictionaryPath.display(), Error.Message())
		})?;

	let Observed =
		Hosted::Coverage::ObservedIn::Fn(WaterDir).map_err(|Error| {
			format!(
				"{}: {}",
				WaterDir.join("Coverage.json").display(),
				Error.Message()
			)
		})?;

	Dictionary.extend(Observed);

	Dictionary.retain(|Name| Hosted::Coverage::Canonical::Fn(Name));

	let Rows = Rows::Fn(&Model, &Dictionary);

	Hosted::File::Ensure::Fn(WaterDir)?;

	let Values:Vec<serde_json::Value> = Rows
		.iter()
		.map(|Row| {
			json!({
				"declared": Row.Declared,
				"id": Row.ID,
				"kind": Row.Kind.As_Str(),
				"name": Row.Name,
				"namespace": Row.Namespace,
				"observed": Row.Observed,
				"surface": Row.Surface,
			})
		})
		.collect();

	Hosted::JSON::Write::Fn(
		&WaterDir.join("SurfaceTable.json"),
		&json!({ "surfaces": Values }),
	)?;

	let Entries:Vec<proc_macro2::TokenStream> = Rows
		.iter()
		.map(|Row| {
			let ID = &Row.ID;

			let Surface = &Row.Surface;

			let Kind = Row.Kind.As_Str();

			let Namespace = &Row.Namespace;

			let Name = &Row.Name;

			let Declared = Row.Declared;

			let Observed = Row.Observed;

			quote::quote! {
				Entry {
					ID: #ID,
					Surface: #Surface,
					Kind: #Kind,
					Namespace: #Namespace,
					Name: #Name,
					Declared: #Declared,
					Observed: #Observed,
				}
			}
		})
		.collect();

	Eliminate::Emit::Write(
		&WaterDir.join("SurfaceTable.rs"),
		&Hosted::Code::Pretty::Fn(
			quote::quote! {
				pub struct Entry {
					pub ID:&'static str,
					pub Surface:&'static str,
					pub Kind:&'static str,
					pub Namespace:&'static str,
					pub Name:&'static str,
					pub Declared:bool,
					pub Observed:bool,
				}

				pub const SURFACE_TABLE:&[Entry] = &[#(#Entries),*];
			},
			"",
		),
		"Core::Surface::Table",
	)
	.map_err(|Each| Each.to_string())?;

	let Array = serde_json::to_string(&Values)
		.map_err(|Error| format!("SurfaceTable_JSON: {Error}"))?;

	let Table_Text = Hosted::TS::As::Fn(&Array, "const");

	let TypeScript =
		Hosted::Template::Apply::Fn(Template, &[("__TABLE__", &Table_Text)]);

	Eliminate::Emit::Write(
		&WaterDir.join("SurfaceTable.ts"),
		&TypeScript,
		"Core::Surface::Table",
	)
	.map_err(|Each| Each.to_string())?;

	Ok(Rows.len())
}