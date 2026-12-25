//! # Emit::Test::Support::Cocoon: Support::Cocoon tests
//!
//! ## Contract
//!
//! - Declares `Write_Cocoon_Fixture`, `Write_Cocoon_RouteState`; each child
//!   owns its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Cocoon/Write_Cocoon_Fixture.rs"]
pub mod Write_Cocoon_Fixture;

#[path = "Cocoon/Write_Cocoon_RouteState.rs"]
pub mod Write_Cocoon_RouteState;
