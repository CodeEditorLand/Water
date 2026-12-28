//! # Addon::Store::Ledger::Runtime: process-wide durable store state
//!
//! ## Contract
//!
//! - `Struct`: the open durable store (when one is configured), the registered
//!   session id for this process and the path of the open store.
//!
//! ## Limits
//!
//! - A plain record; `Lock` owns synchronization.

/// Process-wide durable store state.
pub(super) struct Struct {

	/// Open store, when one is configured.
	pub(super) Store:Option<Durable_Store>,

	/// Registered session id for this process.
	pub(super) Session:u64,

	/// Path of the open store.
	pub(super) Path:String,
}

use Events::Ledger::Durable::Store::Struct as Durable_Store;
