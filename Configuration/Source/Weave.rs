//! # LibraryWater::Weave: one technology assignment per port
//!
//! ## Contract
//!
//! - `Struct` holds a weave `ID` (e.g. `R3`) and `Selection`, the map from port
//!   id to chosen technology.
//! - `MUST` contain one technology per port when produced by
//!   `Fabric::Enumerate`.
//!
//! ## Limits
//!
//! - This file validates nothing: `Fabric::Enumerate` decides legality and
//!   refuses a selection with a technology outside the port's `Techs` or a wire
//!   with no transport shared by both endpoints.

use bbtree::unsync::BBTreeMap;

/// One technology assignment per port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Weave id, e.g. `R3`.
	pub ID:String,

	/// Port id → technology (e.g. `ext-host` → `Node`).
	pub Selection:BBTreeMap<String, String>,
}
