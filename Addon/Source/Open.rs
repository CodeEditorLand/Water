//! # Addon::Open: the `open` napi export
//!
//! ## What this is
//!
//! Opens the durable Events store at the given path in this Node process and
//! registers a `probe` session. `install` already does this when
//! `WATER_EVENTS_STORE` is set; the export lets a caller open a store after
//! load.
//!
//! ## What it refuses
//!
//! - A store that cannot be opened or registered: returned as a typed napi
//!   error (`Events_Store_Open_Failed: ...`).

use napi_derive::napi;

/// Opens the durable event store at `Path`.
#[napi(js_name = "open")]
pub fn Fn(Path:String) -> napi::Result<()> {
	crate::Ledger::Open(&Path).map_err(|Error| {
		napi::Error::from_reason(format!("Events_Store_Open_Failed: {}", Error))
	})
}
