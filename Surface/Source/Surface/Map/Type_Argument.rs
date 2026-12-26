//! # Surface::Surface::Map::Type_Argument: generic type argument
//!
//! ## Contract
//!
//! - `Fn(Type) -> Option<&str>`: extracts the trimmed generic argument between
//!   `<` and `>`, or `None` when absent or empty.
//!
//! ## Limits
//!
//! - Returns `None` for a missing delimiter or an empty inner argument.

/// Extracts the trimmed generic argument between `<` and `>`, or `None` when
/// absent or empty.
pub(super) fn Fn(Type:&str) -> Option<&str> {

	let Open = Type.find('<')?;

	let Close = Type.rfind('>')?;

	if Close <= Open + 1 {
		return None;
	}

	let Inner = Type.get(Open + 1..Close)?.trim();

	if Inner.is_empty() { None } else { Some(Inner) }
}
