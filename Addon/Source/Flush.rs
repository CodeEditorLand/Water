//! # Addon::Flush: the `flush` napi export
//!
//! ## What this is
//!
//! Syncs the durable Events journal when a store is open. Every `record`
//! already commits and syncs its append, so `flush` is a no-op on the ring
//! fallback and a durability barrier on the store.
//!
//! ## What it refuses
//!
//! - A sync failure: returned as a typed napi error (`Events_Flush_Failed`).

use napi_derive::napi;

/// Syncs the durable event store.
#[napi(js_name = "flush")]
pub fn Fn() -> napi::Result<()> {
	crate::Ledger::Flush().map_err(|Error| {
		napi::Error::from_reason(format!("Events_Flush_Failed: {}", Error))
	})
}
