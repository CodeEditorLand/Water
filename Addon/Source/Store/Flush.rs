//! # Addon::Store::Flush: the `flush` napi export
//!
//! ## Contract
//!
//! - `Fn() -> napi::Result<()>`: calls `Ledger::Flush`, syncing the durable
//!   journal when a store is open and doing nothing on the ring fallback.
//! - Refuses a sync failure with `Events_Flush_Failed: <Error>` (mechanism:
//!   `napi::Result` via `map_err`).
//!
//! ## Limits
//!
//! - Does not append rows or open a store; `Record` already commits and syncs
//!   each append.

/// Syncs the durable event store.
#[napi(js_name = "flush")]
pub fn Fn() -> napi::Result<()> {

	crate::Store::Ledger::Flush::Fn().map_err(|Error| {
		napi::Error::from_reason(format!("Events_Flush_Failed: {}", Error))
	})
}

use napi_derive::napi;
