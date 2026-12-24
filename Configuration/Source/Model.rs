//! # LibraryWater::Model: the parsed graph model
//!
//! ## Contract
//!
//! - Declares the model children: `Atom` (the unit of information), `Fabric`
//!   (the parsed graph), `Port` (in/out point), `Role` (port roles), `Weave`
//!   (one technology assignment per port) and `Wire` (directed edge between
//!   ports).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

/// The unit of information.
#[path = "Atom.rs"]
pub mod Atom;

/// Parsed, technology-agnostic graph.
#[path = "Fabric.rs"]
pub mod Fabric;

/// In/out point of the Fabric.
#[path = "Port.rs"]
pub mod Port;

/// Port roles.
#[path = "Role.rs"]
pub mod Role;

/// One technology assignment per port.
#[path = "Weave.rs"]
pub mod Weave;

/// Directed edge between ports.
#[path = "Wire.rs"]
pub mod Wire;
