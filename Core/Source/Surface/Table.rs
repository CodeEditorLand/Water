//! # Core::Surface::Table: generate the shared Rust + TypeScript identity table
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<usize, String>` reads `<WaterDir>/Schema.json` and
//!   `<WaterDir>/Dictionary.json` and writes `<WaterDir>/SurfaceTable.json`,
//!   `<WaterDir>/SurfaceTable.rs` and `<WaterDir>/SurfaceTable.ts` from one
//!   `Rows::Fn` call, returning the row count.
//! - The JSON `surfaces` array, the Rust `SURFACE_TABLE` const and the
//!   TypeScript `SURFACE_TABLE` const carry identical `id`/`surface`/`kind`/
//!   `namespace`/`name`/`declared`/`observed` values in sorted `id` order.
//! - `MUST` refuse a missing or malformed schema or dictionary or an unwritable
//!   output directory (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Writes data tables only; consumers own lookup, gate and join behaviour.

use std::path::Path;

use serde_json::json;
use Schema::Schema::Model;

use crate::Surface::Rows;

/// Writes the shared Rust, TypeScript and JSON identity table into `WaterDir`.
pub fn Fn(WaterDir:&Path) -> Result<usize, String> {
	let SchemaPath = WaterDir.join("Schema.json");

	let SchemaText = Hosted::File::Read(&SchemaPath)
		.map_err(|Error| format!("{}: {Error}", SchemaPath.display()))?;

	let SchemaValue = Hosted::JSON::Parse(&SchemaText)
		.map_err(|Error| format!("{}: {Error}", SchemaPath.display()))?;

	let Model:Model = serde_json::from_value(SchemaValue)
		.map_err(|Error| format!("{}: {Error}", SchemaPath.display()))?;

	let DictionaryPath = WaterDir.join("Dictionary.json");

	let Dictionary = Hosted::Dictionary::Read_Checked(&DictionaryPath)
		.map_err(|Error| {
			format!("{}: {}", DictionaryPath.display(), Error.Message())
		})?;

	let Rows = Rows::Fn(&Model, &Dictionary);

	Hosted::File::Ensure(WaterDir)?;

	let Values:Vec<serde_json::Value> = Rows
		.iter()
		.map(|Row| {
			json!({
				"declared": Row.Declared,
				"id": Row.Id,
				"kind": Row.Kind.As_Str(),
				"name": Row.Name,
				"namespace": Row.Namespace,
				"observed": Row.Observed,
				"surface": Row.Surface,
			})
		})
		.collect();

	Hosted::JSON::Write(
		&WaterDir.join("SurfaceTable.json"),
		&json!({ "surfaces": Values }),
	)?;

	let Entries:Vec<proc_macro2::TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Id = &Row.Id;

			let Surface = &Row.Surface;

			let Kind = Row.Kind.As_Str();

			let Namespace = &Row.Namespace;

			let Name = &Row.Name;

			let Declared = Row.Declared;

			let Observed = Row.Observed;

			quote::quote! {
				Entry {
					Id: #Id,
					Surface: #Surface,
					Kind: #Kind,
					Namespace: #Namespace,
					Name: #Name,
					Declared: #Declared,
					Observed: #Observed,
				},
			}
		})
		.collect();

	let Rust = Hosted::Code::Pretty(
		quote::quote! {
			pub struct Entry {
				pub Id:&'static str,
				pub Surface:&'static str,
				pub Kind:&'static str,
				pub Namespace:&'static str,
				pub Name:&'static str,
				pub Declared:bool,
				pub Observed:bool,
			}

			pub const SURFACE_TABLE:&[Entry] = &[#(#Entries),*];
		},
		&Hosted::Provenance::Line("Core::Surface::Table"),
	);

	Eliminate::Emit::Fn(
		&WaterDir.join("SurfaceTable.rs"),
		&Rust,
		&Eliminate::Options::Struct::Default(),
	)
	.map_err(|Each| Each.to_string())?;

	let Array = serde_json::to_string(&Values)
		.map_err(|Error| format!("SurfaceTable_JSON: {Error}"))?;

	let mut TypeScript = Hosted::Text::Builder::New();

	TypeScript.Line(&Hosted::TS::Comment(&Hosted::Provenance::Bare(
		"Core::Surface::Table",
	)));

	TypeScript.Line(&Hosted::TS::Export(&Hosted::TS::Const(
		"SURFACE_TABLE",
		None,
		&format!("{Array} as const"),
	)));

	Eliminate::Emit::Fn(
		&WaterDir.join("SurfaceTable.ts"),
		&TypeScript.Finish(),
		&Eliminate::Options::Struct::Default(),
	)
	.map_err(|Each| Each.to_string())?;

	Ok(Rows.len())
}
