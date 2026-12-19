//! # Water::Weave: one technology assignment per port
//!
//! ## What this is
//!
//! A weave selects exactly one technology per port (a route such as `R3` or
//! `R5` is a weave). `Fabric::Enumerate` decides whether a selection is legal:
//! every port has a technology and every wire has a transport shared by both
//! endpoints.
//!
//! ## What it refuses
//!
//! - A selection with a technology outside the port's `Techs` or a wire with no
//!   shared transport: refused by `Fabric::Enumerate`.

use std::collections::BTreeMap;

/// One technology assignment per port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Weave id, e.g. `R3`.
	pub ID:String,

	/// Port id → technology (e.g. `ext-host` → `Node`).
	pub Selection:BTreeMap<String, String>,
}
