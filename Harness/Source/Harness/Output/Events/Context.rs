//! # Harness::Harness::Output::Events::Context: Context
//!
//! ## Contract
//!
//! - Leaf `Context` of `Harness::Harness::Output::Events`; the parent router
//!   contract applies.

/// The run facts recorded beside the events.
pub struct Struct<'a> {

	/// The VS Code checkout the run used.
	pub Editor:&'a Path,

	/// Number of packages the environment provisioner installed.
	pub Installed:usize,

	/// The main node inspector port.
	pub Port:u16,

	/// The resolved VS Code server tree root.
	pub ServerRoot:&'a Path,

	/// The synthetic extension prepared for this run, when one was built.
	pub Synthetic:Option<&'a crate::Harness::Synthetic::Prepared::Struct>,

	/// The harness output root.
	pub WaterDir:&'a Path,
}

use std::path::Path;
