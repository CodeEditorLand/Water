//! # Parity::Parity::Replay::Read_Surfaces: Read Surfaces
//!
//! ## Contract
//!
//! - Leaf `Read_Surfaces` of `Parity::Parity::Replay`; the parent router contract applies.

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::Contract::Row::Struct as Row;
use super::String_Lit;

/// Parses one `Surfaces.rs` file's `SURFACES` and `NATIVE` tables into the
/// supplied maps.
pub(super) fn Fn(
	Path:&Path,

	Providers:&mut BBTreeMap<String, Row>,

	Native:&mut BBTreeMap<String, BBTreeMap<String, BBTreeSet<String>>>,
) -> Result<(), String> {
	let Text = Hosted::File::Read::Fn(Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let File = syn::parse_file(&Text)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	for Item in File.items {
		let syn::Item::Const(Const) = Item else {
			continue;
		};

		let Name = Const.ident.to_string();

		if Name != "SURFACES" && Name != "NATIVE" {
			continue;
		}

		let Expr = match *Const.expr {
			syn::Expr::Reference(Reference) => *Reference.expr,

			Other => Other,
		};

		let syn::Expr::Array(Array) = Expr else {
			continue;
		};

		for Elem in Array.elems {
			let syn::Expr::Struct(Row) = Elem else {
				continue;
			};

			let mut Surface = String::new();

			let mut Provider = String::new();

			let mut Tile = String::new();

			let mut State = String::new();

			let mut Args = String::new();

			let mut Result = String::new();

			for Field in Row.fields {
				let syn::Member::Named(FieldName) = Field.member else {
					continue;
				};

				let Some(Value) = String_Lit::Fn(&Field.expr) else {
					continue;
				};

				match FieldName.to_string().as_str() {
					"Surface" => Surface = Value,

					"Provider" => Provider = Value,

					"Tile" => Tile = Value,

					"State" => State = Value,

					"Args" => Args = Value,

					"Result" => Result = Value,

					_ => {},
				}
			}

			if Surface.is_empty() {
				continue;
			}

			if Name == "SURFACES" {
				Providers.insert(Surface, Row { Provider, Tile, State });
			} else if Name == "NATIVE" {
				Native
					.entry(Surface)
					.or_default()
					.entry(Args)
					.or_default()
					.insert(Result);
			}
		}
	}

	Ok(())
}
