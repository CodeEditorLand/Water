//! # Addon::Store::Drain: the `drain` napi export
//!
//! ## Contract
//!
//! - `Fn() -> napi::Result<String>`: drains rows as a serialized JSON array
//!   string; when a durable store is open it returns rows since the session
//!   cursor and clears the in-memory ring, otherwise it takes the whole ring.
//! - Refuses a poisoned store or failed durable drain with
//!   `Events_Drain_Failed: <Error>` (mechanism: `napi::Result` via `map_err`).
//! - Refuses a ring take or serialization failure as a typed napi error
//!   (mechanism: `napi::Result` via `map_err`).
//!
//! ## Limits
//!
//! - Ignores the ring-clear error on the durable path (`let _ =
//!   Events::Ring::Take::Fn()`).
//! - Does not retry or repair a failed store.

/// Drains events since the cursor (or the whole ring) as a JSON array string.
#[napi(js_name = "drain")]
pub fn Fn() -> napi::Result<String> {

	Events::Record::Serialize::Fn(
		&(match crate::Store::Ledger::Drain::Fn().map_err(|Error| {
			napi::Error::from_reason(format!("Events_Drain_Failed: {}", Error))
		})? {
			Some(Rows) => {
				let _ = Events::Ring::Take::Fn();

				Rows
			},

			None => {
				Events::Ring::Take::Fn().map_err(napi::Error::from_reason)?
			},
		}),
	)
	.map_err(napi::Error::from_reason)
}

use napi_derive::napi;
