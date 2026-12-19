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
	/// Ports in the Fabric.
	pub Ports:Vec<crate::Port::Struct>,

	/// Wires in the Fabric.
	pub Wires:Vec<crate::Wire::Struct>,

	/// Legal weaves.
	pub Weaves:Vec<crate::Weave::Struct>,
}

impl Struct {
	/// Finds a port by id.
	pub fn Find(&self, ID:&str) -> Option<&crate::Port::Struct> {
		self.Ports.iter().find(|Port| Port.ID == ID)
	}
}
