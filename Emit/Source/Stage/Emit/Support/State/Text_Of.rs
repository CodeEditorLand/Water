//! # Emit::Emit::Support::State::Text_Of: typed text column reader
//!
//! ## Contract
//!
//! - `Fn(Row:&Store::Derived::Row::Type, Name:&str) -> Option<String>`: the
//!   text value of the named column of one derived row, or `None` when the
//!   column is absent or not a text value.
//!
//! ## Limits
//!
//! - Reads one column only; it does not validate the row against its schema.

/// The text value of the named column of one derived row.
pub(in super::super::super) fn Fn(
	Row:&Store::Derived::Row::Type,

	Name:&str,
) -> Option<String> {
	Row.Values.iter().find_map(|Column| {
		if Column.Name != Name {
			return None;
		}

		match &Column.Value {
			Store::Derived::Value::Enum::Text(Text) => Some(Text.clone()),

			_ => None,
		}
	})
}
