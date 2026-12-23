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
//!   skeleton: the TypeScript machine parses the authored skeleton with OXC, replaces
//!   only the `SURFACE_TABLE` initialiser with a typed `Model::Value`, renders
//!   it through OXC codegen and typechecks the result with tsrs.
//! - `MUST` refuse a missing or malformed schema or dictionary, malformed
//!   coverage, or an unwritable output directory (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Writes data tables only; consumers own lookup, gate and join behaviour.

use std::path::Path;

use serde_json::json;
use Schema::Schema::Model;
use Syntactic::TypeScript::Machine;

use crate::Surface::{Entry::Entry, Rows};

/// Authored `SurfaceTable.ts` skeleton the TypeScript machine patches; `include_str!`
/// tracks it so cargo rebuilds when it changes.
const SurfaceTable_Skeleton:&str = include_str!("SurfaceTable.ts");

/// Renders `SurfaceTable.ts` through the TypeScript machine.
fn Surface_Source(Rows:&[Entry]) -> Result<String, String> {
	use Syntactic::TypeScript::Model::Value;

	let RowItems:Vec<Value> = Rows
		.iter()
		.map(|Row| {
			Value::InlineObject(vec![
				("declared".to_string(), Value::Bool(Row.Declared)),
				("id".to_string(), Value::String(Row.ID.clone())),
				(
					"kind".to_string(),
					Value::String(Row.Kind.As_Str().to_string()),
				),
				("name".to_string(), Value::String(Row.Name.clone())),
				("namespace".to_string(), Value::String(Row.Namespace.clone())),
				("observed".to_string(), Value::Bool(Row.Observed)),
				("surface".to_string(), Value::String(Row.Surface.clone())),
			])
		})
		.collect();

	let Table = Value::AsConst(Box::new(Value::Array(RowItems)));

	let Patches:[(String, Value); 1] = [("SURFACE_TABLE".to_string(), Table)];

	Machine::Run(SurfaceTable_Skeleton, &Patches)
		.map_err(|Error| format!("SurfaceTable.ts:{Error}"))
}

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

	Eliminate::Emit::Write(
		&WaterDir.join("SurfaceTable.ts"),
		&Surface_Source(&Rows)?,
		"Core::Surface::Table",
	)
	.map_err(|Each| Each.to_string())?;

	Ok(Rows.len())
}
