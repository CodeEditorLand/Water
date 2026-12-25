//! # Emit::Test::Support::Fixture: Support::Fixture tests
//!
//! ## Contract
//!
//! - Declares `Fixture_Routes`, `Map_Row`, `Route_Row`, `Setup`,
//!   `Write_RouteState`; each child owns its test or fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Fixture/Fixture_Routes.rs"]
pub mod Fixture_Routes;

#[path = "Fixture/Map_Row.rs"]
pub mod Map_Row;

#[path = "Fixture/Route_Row.rs"]
pub mod Route_Row;

#[path = "Fixture/Setup.rs"]
pub mod Setup;

#[path = "Fixture/Write_RouteState.rs"]
pub mod Write_RouteState;
