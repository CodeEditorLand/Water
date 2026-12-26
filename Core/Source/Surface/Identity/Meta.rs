//! # Core::Surface::Identity::Meta: optional joined-row metadata
//!
//! ## Contract
//!
//! - `Struct`: optional metadata used to fill a joined row: `Kind` (callable or
//!   field), `Namespace` (owning interface or namespace name) and `Name` (leaf
//!   name).
//!
//! ## Limits
//!
//! - A plain record; it does not validate or derive its fields.

/// Optional metadata used to fill a joined row.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Struct {

	/// Callable or field.
	pub Kind:Kind::Enum,

	/// Owning interface or namespace name.
	pub Namespace:String,

	/// Leaf name.
	pub Name:String,
}

use super::Kind;
