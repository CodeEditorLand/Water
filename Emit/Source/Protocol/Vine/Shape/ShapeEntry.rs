//! # Emit::Vine::Shape::ShapeEntry: One shape row plus its resolved `$` methods
//!
//! ## Contract
//!
//! - Leaf `Shape::ShapeEntry` of `Emit::Vine`; the parent router contract
//!   applies.

/// One shape row plus its resolved `$` methods.
pub(crate) struct Struct {

	/// Exact shape-level surface (`ExtHostRPC/<Shape>`).
	pub(crate) Surface:String,

	/// Shape segment after `ExtHostRPC/`.
	pub(crate) Shape:String,

	/// Derived side (`MainThread`, `ExtHost` or `Other`).
	pub(crate) Side:String,

	/// Exact `$` method names, sorted deterministically.
	pub(crate) Methods:BBTreeSet<String>,
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::RPC::Row::Struct as Row;
