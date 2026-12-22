//! # LibraryWater::Fabric: parsed, technology-agnostic graph
//!
//! ## Contract
//!
//! - `Struct`: holds the Fabric's `Port`, `Wire`, and legal `Weave` lists.
//! - `Find(&self, ID:&str) -> Option<&crate::Port::Struct>`: returns the first
//!   port whose `ID` equals `ID`.
//! - Refuses an unknown port id by returning `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Does not validate the graph or enforce unique port ids; `Find` returns the
//!   first match.
//! - `Enumerate`, `Legal`, and `Strand` own weave validation, transport
//!   legality, and path enumeration.

/// Validates a technology selection into a weave.
pub mod Enumerate;

/// Checks transport legality for a wire.
pub mod Legal;

/// Enumerates legal paths between ports.
pub mod Strand;

/// Parsed graph of ports, wires and weaves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Port in the Fabric.
	pub Port:Vec<crate::Port::Struct>,

	/// Wire in the Fabric.
	pub Wire:Vec<crate::Wire::Struct>,

	/// Legal weaves.
	pub Weave:Vec<crate::Weave::Struct>,
}

impl Struct {

	/// Finds a port by id.
	pub fn Find(&self, ID:&str) -> Option<&crate::Port::Struct> {
		self.Port.iter().find(|Port| Port.ID == ID)
	}
}
