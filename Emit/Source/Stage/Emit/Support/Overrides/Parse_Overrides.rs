//! # Emit::Emit::Support::Overrides::Parse_Overrides: parse authored Overrides.rs
//!
//! ## Contract
//!
//! - `Fn(Text:&str) -> Result<Vec<OverrideRow::Struct>, String>`: parses `pub
//!   const OVERRIDES:&[Row] = &[Row { .. }, ..];` from authored `Overrides.rs`
//!   with `syn`.
//! - Refuses malformed source, a missing `OVERRIDES` const, a non-array
//!   expression, a non-struct row, an unnamed field, a non-string value or an
//!   unknown field (`Override_Invalid:*`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reads only the `OVERRIDES` const; other items are ignored.

/// Parses `pub const OVERRIDES:&[Row] = &[Row { .. }, ..];` from authored
/// `Overrides.rs` with `syn`.
pub(in super::super::super) fn Fn(
	Text:&str,
) -> Result<Vec<OverrideRow::Struct>, String> {

	let File = syn::parse_file(Text)
		.map_err(|Error| format!("Override_Invalid:{}", Error))?;

	let mut Rows = Vec::new();

	let mut Found = false;

	for Item in File.items {
		let syn::Item::Const(Const) = Item else {
			continue;
		};

		if Const.ident != "OVERRIDES" {
			continue;
		}

		Found = true;

		let Expr = match *Const.expr {
			syn::Expr::Reference(Reference) => *Reference.expr,

			Other => Other,
		};

		let syn::Expr::Array(Array) = Expr else {
			return Err("Override_Invalid:OVERRIDES_not_array".into());
		};

		for Elem in Array.elems {
			let syn::Expr::Struct(Struct) = Elem else {
				return Err("Override_Invalid:OVERRIDES_row_not_struct".into());
			};

			let mut Row = OverrideRow::Struct::default();

			for Field in Struct.fields {
				let syn::Member::Named(Name) = Field.member else {
					return Err(
						"Override_Invalid:OVERRIDES_field_unnamed".into()
					);
				};

				let Key = Name.to_string();

				let Value = Expr_String::Fn(&Field.expr)
					.ok_or_else(|| format!("Override_Invalid:{}", Key))?;

				match Key.as_str() {
					"Surface" => Row.Surface = Some(Value),

					"Tile" => Row.Tile = Some(Value),

					"Match" => Row.Match = Some(Value),

					"Provider" => Row.Provider = Some(Value),

					"State" => Row.State = Some(Value),

					_ => {
						return Err(format!(
							"Override_Invalid:Unknown_Field:{}",

							Key
						));
					},
				}
			}

			Rows.push(Row);
		}
	}

	if !Found {
		return Err("Override_Invalid:OVERRIDES_missing".into());
	}

	Ok(Rows)
}

use super::{Expr_String, OverrideRow};
