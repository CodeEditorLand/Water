//! # Node::Test::Build::Support::Files: Files fixtures

//! ## Contract
//!
//! - Declares `Patch`, `Native_Patch`, `Node`; each child owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Files/Patch.rs"]
pub mod Patch;

#[path = "Files/Native_Patch.rs"]
pub mod Native_Patch;

#[path = "Files/Node.rs"]
pub mod Node;
