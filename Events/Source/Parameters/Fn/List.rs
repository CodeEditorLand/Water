//! # Parameters::Fn::List: comma-separated environment list
//!
//! ## Contract
//!
//! - `Fn(Name) -> Vec<String>`: splits a comma-separated environment variable
//!   into trimmed non-empty items; an unset variable yields an empty list.
//!
//! ## Limits
//!
//! - Trims and drops empty items only; it does not validate item text.

/// Implementation detail: splits a comma-separated environment variable into
/// trimmed non-empty items; an unset variable yields an empty list.
pub(super) fn Fn(Name:&str) -> Vec<String> {

	std::env::var(Name)
		.map(|Item| {
			Item.split(',')
				.map(|Each| Each.trim().to_string())
				.filter(|Each| !Each.is_empty())
				.collect()
		})
		.unwrap_or_default()
}
