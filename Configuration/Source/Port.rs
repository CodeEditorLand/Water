//! # LibraryWater::Port: in/out point of the Fabric
//!
//! ## Contract
//!
//! - `Struct`: one identifiable in/out point (surface, boundary, host or
//!   capability) with `ID`, `Role`, `Transports`, `Techs`, `In` (accepted atom
//!   shapes) and `Out` (emitted atom shapes).
//! - Refuses nothing at this level: plain data struct (mechanism: type).
//!
//! ## Limits
//!
//! - Does not validate that `ID` is unique, that `Transports` or `Techs` are
//!   non-empty, or that `In`/`Out` name known atom shapes.
//! - `Fabric::Enumerate` checks only that a selected technology is listed in
//!   `Techs` and that wire transports are legal; it does not reject an empty
//!   `Transports` list on its own.

/// In/out point of the Fabric.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Stable port id, e.g. `VSCodeAPI/workspace/openTextDocument`.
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
