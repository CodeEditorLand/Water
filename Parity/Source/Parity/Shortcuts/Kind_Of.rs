//! # Parity::Parity::Shortcuts::Kind_Of: store index kind from namespace
//!
//! ## Contract
//!
//! - `Fn(Surface:&str) -> &'static str`: derives the store index kind from the
//!   surface namespace: `commands` -> `handler`, `languages` -> `grammar`,
//!   `configuration` -> `default`, otherwise `pure`.
//!
//! ## Limits
//!
//! - Pure namespace lookup; no validation of the surface name.

/// Derives the store index kind from the surface namespace.
pub fn Fn(Surface:&str) -> &'static str {

	let Parts:Vec<&str> = Surface.split('/').collect();

	if Parts.contains(&"commands") {
		return "handler";
	}

	if Parts.contains(&"languages") {
		return "grammar";
	}

	if Parts.contains(&"configuration") {
		return "default";
	}

	"pure"
}
