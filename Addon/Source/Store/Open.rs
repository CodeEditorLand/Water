//! # Addon::Store::Open: the `open` napi export
//!
//! ## Contract
//!
//! - `Fn(Path:String) -> napi::Result<()>`: opens the durable Events store at
//!   `Path` through `Ledger::Open` and registers a `probe` session.
//! - Refuses a store that cannot be opened or registered with
//!   `Events_Store_Open_Failed: <Error>` (mechanism: `napi::Result` via
//!   `map_err`).
//!
//! ## Limits
//!
//! - An empty or whitespace-only path is accepted as a no-op by `Ledger::Open`;
//!   this export does not reject it.
//! - Does not close a previously open store when switching paths.

/// Opens the durable event store at `Path`.
#[napi(js_name = "open")]
pub fn Fn(Path:String) -> napi::Result<()> {

	crate::Store::Ledger::Open::Fn(&Path).map_err(|Error| {
		napi::Error::from_reason(format!("Events_Store_Open_Failed: {}", Error))
	})
}

use napi_derive::napi;
