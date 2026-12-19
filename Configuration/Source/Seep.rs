//! # Water::Seep: one traversal of a wire
//!
//! ## What this is
//!
//! A Seep is one crossing of a wire: source port, target port, transport,
//! declared abilities, direction, invariants (lossless, idempotent, bounded,
//! guarded, skip-host), flow id, depth and digest. `Seep::Check` validates the
//! hop matrix and builds the row.
//!
//! ## What it refuses
//!
//! - A hop that is not legal (see `Seep::Check`): refused with a typed error.

pub mod Check;

/// One traversal of a wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Seep id, e.g. `seep:<from>/<to>`.
	pub ID:String,

	/// Source port id.
	pub From:String,

	/// Target port id.
	pub To:String,

	/// Transport used.
	pub Transport:String,

	/// Declared abilities (`Pass`, `Encode`, `Trace`, `Tee`, `Tunnel`, ...).
	pub Abilities:Vec<String>,

	/// `request` or `event`.
	pub Direction:String,

	/// Lossless or declared `lossy`.
	pub Lossless:bool,

	/// Safe to run twice.
	pub Idempotent:bool,

	/// Bounded depth / queue.
	pub Bounded:bool,

	/// Guard / auth applies.
	pub Guarded:bool,

	/// Skips the host (S→B→S).
	pub SkipHost:bool,

	/// Flow id.
	pub Flow:String,

	/// Recursion depth.
	pub Depth:u16,

	/// sha256 seal of the seep row.
	pub Digest:String,
}
