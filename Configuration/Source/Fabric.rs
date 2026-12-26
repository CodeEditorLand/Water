//! # LibraryWater::Fabric: parsed, technology-agnostic graph
//!
//! ## Contract
//!
//! - `Struct`: holds the Fabric's `Port`, `Wire`, and legal `Weave` lists.
//! - `Find::Fn(&self, ID:&str) -> Option<&crate::Port::Struct>`: returns the
//!   first port whose `ID` equals `ID`.
//! - Refuses an unknown port id by returning `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Does not validate the graph or enforce unique port ids; `Find` returns the
//!   first match.
//! - `Enumerate`, `Legal`, and `Strand` own weave validation, transport
//!   legality, and path enumeration.

/// Validates a technology selection into a weave.
#[path = "Fabric/Enumerate.rs"]
pub mod Enumerate;

/// Checks transport legality for a wire.
#[path = "Fabric/Legal.rs"]
pub mod Legal;

/// Enumerates legal paths between ports.
#[path = "Fabric/Strand.rs"]
pub mod Strand;

/// Finds a port by id.
#[path = "Fabric/Find.rs"]
pub mod Find;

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
