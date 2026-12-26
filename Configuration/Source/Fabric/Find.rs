//! # LibraryWater::Fabric::Find: find a port by id
//!
//! ## Contract
//!
//! - `Struct::Find(&self, ID:&str) -> Option<&crate::Port::Struct>`: returns
//!   the first port whose `ID` equals `ID`.
//! - Refuses an unknown port id by returning `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Returns the first match only; does not validate unique port ids.

impl Struct {

	/// Finds a port by id.
	pub fn Find(&self, ID:&str) -> Option<&crate::Port::Struct> {
		self.Port.iter().find(|Port| Port.ID == ID)
	}
}

use super::Struct;
