//! # Surface::Surface::Map::Register_Name: exact register name
//!
//! ## Contract
//!
//! - `Fn(Field) -> String`: `register` + the field name with its first
//!   character upper-cased.
//!
//! ## Limits
//!
//! - Empty field names yield `register`.

/// `register` + the field name with its first character upper-cased.
pub(super) fn Fn(Field:&str) -> String {

	let mut Chars = Field.chars();

	match Chars.next() {
		Some(First) => {
			format!("register{}{}", First.to_ascii_uppercase(), Chars.as_str())
		},

		None => "register".to_string(),
	}
}
