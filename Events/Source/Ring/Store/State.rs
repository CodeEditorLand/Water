//! # Events::Ring::Store::State: the in-memory ring state
//!
//! ## Contract
//!
//! - `Struct` holds the ordered `Map` (`BBTreeMap<u64, Row::Struct>` keyed by
//!   monotonic sequence), the next sequence `Next` and the current `Count`.
//!
//! ## Limits
//!
//! - A plain record; callers lock it and maintain `Count`.

use bbtree::unsync::BBTreeMap;

/// The store state: ordered rows, next sequence, current count.
pub struct Struct {
	/// Rows keyed by sequence.
	pub Map:BBTreeMap<u64, crate::Record::Row::Struct>,

	/// Next sequence number.
	pub Next:u64,

	/// Number of rows in `Map`.
	pub Count:usize,
}
