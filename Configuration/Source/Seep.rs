//! # LibraryWater::Seep: one traversal of a wire
//!
//! ## Contract
//!
//! - `Struct`: one crossing of a wire with `ID`, `From`, `To`, `Transport`,
//!   `Abilities`, `Direction`, the `Lossless`/`Idempotent`/`Bounded`/`Guarded`/
//!   `SkipHost` flags, `Flow`, `Depth` and sha256 `Digest`.
//! - `Seep::Check::Fn` validates the hop matrix and builds the row.
//! - Refuses nothing at this level: plain data struct (mechanism: type);
//!   `Seep::Check` owns hop validation.
//!
//! ## Limits
//!
//! - Does not validate field values, enforce the recorded flags, or compute
//!   `Digest`.

/// Validates a hop against the hop matrix.
#[path = "Seep/Check.rs"]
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
