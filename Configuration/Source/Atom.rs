//! # Water::Atom: the unit of information
//!
//! ## What this is
//!
//! One atom crossing a wire: identifier, shape, bytes, direction (request or
//! event). Profiles aggregate bytes per atom shape.
//!
//! ## What it refuses
//!
//! - An atom without a shape: shape is required so a wire can be matched
//!   against the target port's `In` list.

/// A unit of information carried by a wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Stable atom id, e.g. `Uri`, `OpenOptions`.
	pub ID:String,

	/// Shape name the wire transports.
	pub Shape:String,

	/// Observed size in bytes.
	pub Bytes:usize,

	/// `request` or `event`.
	pub Direction:String,
}
