//! # Emit::Test::Support::Override: Support::Override tests
//!
//! ## Contract
//!
//! - Declares `Generated`, `Override_Root`, `Write_Overrides`,
//!   `Write_Protocol`, `Write_Shortcuts`; each child owns its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Override/Generated.rs"]
pub mod Generated;

#[path = "Override/Override_Root.rs"]
pub mod Override_Root;

#[path = "Override/Write_Overrides.rs"]
pub mod Write_Overrides;

#[path = "Override/Write_Protocol.rs"]
pub mod Write_Protocol;

#[path = "Override/Write_Shortcuts.rs"]
pub mod Write_Shortcuts;
