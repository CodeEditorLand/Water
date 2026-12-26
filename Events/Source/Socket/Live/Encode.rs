//! # Events::Socket::Live::Encode: encode one live line
//!
//! ## Contract
//!
//! - `Fn(PID:u32, Meta:&Meta::Struct, Row:&Row::Struct) -> String`: renders one
//!   newline-terminated JSON line carrying `pid`, the session metadata
//!   (`parser`, `path`, `revision`) and `row`.
//!
//! ## Limits
//!
//! - Fills `pid` from the argument; it does not validate it.

/// Encodes one live line (with trailing newline).
pub fn Fn(
	PID:u32,

	Meta:&crate::Ledger::Durable::Meta::Struct,

	Row:&crate::Record::Row::Struct,
) -> String {

	format!(
		"{}\n",

		serde_json::json!({
			"parser": Meta.Parser,
			"path": Meta.Path,
			"pid": PID,
			"revision": Meta.Revision,
			"row": Row.To_Value()
		})
	)
}
