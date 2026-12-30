//! # Events::Ledger::Durable::Event: one durable event row
//!
//! ## Contract
//!
//! - `Struct`: one durable event row with its ledger address: `Session`
//!   (session id), `Seq` (sequence within the session, 0-based, dense) and
//!   `Row` (the row payload).
//!
//! ## Limits
//!
//! - A plain record; the store validates its address.

/// One durable event row with its ledger address.
#[derive(Clone, Debug)]
pub struct Struct {

	/// Session id.
	pub Session:u64,

	/// Sequence within the session (0-based, dense).
	pub Seq:u64,

	/// The row payload.
	pub Row:crate::Record::Row::Struct,
}
