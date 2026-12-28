//! # LibraryWater::Wire: directed edge between ports
//!
//! ## Contract
//!
//! - `Struct` is a directed edge `From` → `To` with the `Transports` it may
//!   use, the `Atoms` it carries and a `Cost` annotation (higher = more
//!   expensive).
//!
//! ## Limits
//!
//! - This file validates nothing: `Fabric::Legal` decides whether a transport
//!   exists on both endpoints.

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
