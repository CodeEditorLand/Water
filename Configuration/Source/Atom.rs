//! # LibraryWater::Atom: the unit of information
//!
//! ## Contract
//!
//! - `Struct`: one atom crossing a wire with `ID`, `Shape`, `Bytes`, and
//!   `Direction` (`request` or `event`).
//! - Refuses an atom without a `Shape` field at construction (mechanism:
//!   required non-optional `String` field type).
//!
//! ## Limits
//!
//! - Does not validate that `ID` or `Shape` is non-empty, or that `Direction`
//!   is `request` or `event`; those are caller conventions.
//! - Does not compute or verify `Bytes`; `Profile` aggregates it.

/// A unit of information carried by a wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Stable atom id, e.g. `URI`, `OpenOptions`.
	pub ID:String,

	/// Shape name the wire transports.
	pub Shape:String,

	/// Observed size in bytes.
	pub Bytes:usize,

	/// `request` or `event`.
	pub Direction:String,
}
