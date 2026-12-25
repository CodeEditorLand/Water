//! # LibraryExtension::Test::Probe::Support::Compiled: Compiled fixtures

//! ## Contract
//!
//! - Declares `UI_Runner_JS`, `UI_VSCode_JS`, `Probe_JS`, `Runner_JS`,
//!   `Preload_JS`, `Child_JS`; each child owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Compiled/UI_Runner_JS.rs"]
pub mod UI_Runner_JS;

#[path = "Compiled/UI_VSCode_JS.rs"]
pub mod UI_VSCode_JS;

#[path = "Compiled/Probe_JS.rs"]
pub mod Probe_JS;

#[path = "Compiled/Runner_JS.rs"]
pub mod Runner_JS;

#[path = "Compiled/Preload_JS.rs"]
pub mod Preload_JS;

#[path = "Compiled/Child_JS.rs"]
pub mod Child_JS;
