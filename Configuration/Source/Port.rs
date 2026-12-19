//! # Water::Port: in/out point of the Fabric
//!
//! ## What this is
//!
//! A port is anything with an identity that can receive or emit information:
//! a surface, a boundary, a host or a capability. It carries the transports it
//! speaks and the technologies that can sit there.
//!
//! ## What it refuses
//!
//! - A port with no transports or no technologies: such a port can never be
//!   part of a legal weave (`Fabric::Enumerate` refuses it).

/// In/out point of the Fabric.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Stable port id, e.g. `VSCodeApi/workspace/openTextDocument`.
	pub ID:String,

	/// Role in the Fabric.
	pub Role:crate::Role::Enum,

	/// Transports this port speaks (e.g. `RPCProtocol`, `ShellIPC`).
	pub Transports:Vec<String>,

	/// Technologies that can sit at this port (e.g. `Node`, `Rust`).
	pub Techs:Vec<String>,

	/// Atom shapes accepted.
	pub In:Vec<String>,

	/// Atom shapes emitted.
	pub Out:Vec<String>,
}
