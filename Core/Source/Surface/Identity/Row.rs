//! # Core::Surface::Identity::Row: one deterministic surface row
//!
//! ## Contract
//!
//! - `Struct`: one deterministic surface row: `Surface` (full surface
//!   identity), optional owning `Tile`, `Kind` (callable or field), `Namespace`
//!   (owning interface or namespace name), `Name` (leaf name), and whether the
//!   surface was `Declared` and/or `Observed`.
//!
//! ## Limits
//!
//! - A plain record; it does not validate or derive its fields.

/// One deterministic surface row.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Struct {

	/// Full surface identity.
	pub Surface:Surface::Type,

	/// Optional owning tile.
	pub Tile:Option<String>,

	/// Callable or field.
	pub Kind:Kind::Enum,

	/// Owning interface or namespace name.
	pub Namespace:String,

	/// Leaf name.
	pub Name:String,

	/// Whether the surface was declared.
	pub Declared:bool,

	/// Whether the surface was observed.
	pub Observed:bool,
}

use super::{Kind, Surface};
