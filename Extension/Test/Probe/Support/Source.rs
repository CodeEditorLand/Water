//! # LibraryExtension::Test::Probe::Support::Source: Source fixtures

//! ## Contract
//!
//! - Declares `_UI_Runner_Source`, `_UI_VSCode_Source`, `_Probe_Source`,
//!   `_Runner_Source`, `_Preload_Source`, `_Child_Source`; each child owns its
//!   fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Source/_UI_Runner_Source.rs"]
pub mod _UI_Runner_Source;

#[path = "Source/_UI_VSCode_Source.rs"]
pub mod _UI_VSCode_Source;

#[path = "Source/_Probe_Source.rs"]
pub mod _Probe_Source;

#[path = "Source/_Runner_Source.rs"]
pub mod _Runner_Source;

#[path = "Source/_Preload_Source.rs"]
pub mod _Preload_Source;

#[path = "Source/_Child_Source.rs"]
pub mod _Child_Source;
