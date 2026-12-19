//! # Water::Fabric: parsed, technology-agnostic graph
//!
//! ## What this is
//!
//! The Fabric holds ports, wires and weaves. `Fabric::Legal` decides whether a
//! transport may cross a wire, `Fabric::Enumerate` validates a technology
//! selection into a legal weave, and `Fabric::Strand` enumerates every legal
//! path between two ports.
//!
//! ## What it refuses
//!
//! - A selection with an unknown technology or an illegal wire: refused by
//!   `Fabric::Enumerate`.
//! - A strand with no path: `Fabric::Strand` returns an empty list; the caller
//!   refuses it.

pub mod Enumerate;

pub mod Legal;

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
