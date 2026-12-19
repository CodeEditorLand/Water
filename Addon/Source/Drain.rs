//! # Addon::Drain: the `drain` napi export
//!
//! ## What this is
//!
//! When a durable store is open, returns rows since the session's persisted
//! cursor and advances the cursor (clearing the ring so it stays bounded);
//! otherwise takes every row from the in-memory ring. Returns a JSON array
//! string (serialized in Rust).
//!
//! ## What it refuses
//!
//! - A poisoned store, a failed durable drain, or a serialization failure:
//!   returned as a typed napi error.

use napi_derive::napi;

/// Drains events since the cursor (or the whole ring) as a JSON array string.
#[napi(js_name = "drain")]
pub fn Fn() -> napi::Result<String> {
	let Rows = match crate::Ledger::Drain().map_err(|Error| {
		napi::Error::from_reason(format!("Events_Drain_Failed: {}", Error))
	})? {
		Some(Rows) => {
			let _ = Events::Take::Fn();

			Rows
		},

		None => Events::Take::Fn().map_err(napi::Error::from_reason)?,
	};

	Events::Serialize::Fn(&Rows).map_err(napi::Error::from_reason)
}
