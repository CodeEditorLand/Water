//! # Addon::Drain: the `drain` napi export
//!
//! ## What this is
//!
//! Takes every row from the `Events` store and returns a JSON array string
//! (serialized in Rust).
//!
//! ## What it refuses
//!
//! - A poisoned store or serialization failure: returned as a napi error.

use napi_derive::napi;

/// Takes the in-memory events as a JSON array string.
#[napi(js_name = "drain")]
pub fn Fn() -> napi::Result<String> {
	let Rows = Events::Take::Fn().map_err(napi::Error::from_reason)?;

	Events::Serialize::Fn(&Rows).map_err(napi::Error::from_reason)
}
