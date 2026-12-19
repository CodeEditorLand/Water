//! # Water::Wire: directed edge between ports
//!
//! ## What this is
//!
//! A directed edge `From → To` carrying the transports it may use, the atom
//! shapes it carries and a cost annotation (used to rank strands, never to
//! delete them).
//!
//! ## What it refuses
//!
//! - Nothing at this level: legality is decided by `Fabric::Legal` (transport
//!   must exist on both endpoints).

/// Directed edge between two ports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Source port id.
	pub From:String,

	/// Target port id.
	pub To:String,

	/// Transports this edge may cross with.
	pub Transports:Vec<String>,

	/// Atom shapes carried.
	pub Atoms:Vec<String>,

	/// Cost annotation (higher = more expensive).
	pub Cost:u64,
}
