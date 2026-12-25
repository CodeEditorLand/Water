//! # Emit::Test::Support::Fixture: Support::Fixture tests
//!
//! ## Contract
//!
//! - Declares `Row`, `Row_Candidates`, `Setup`, `Write_Map`,
//!   `Write_RouteState`, `Write_RouteState_Rows`; each child owns its test or
//!   fixture.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Fixture/Row.rs"]
pub mod Row;

#[path = "Fixture/Row_Candidates.rs"]
pub mod Row_Candidates;

#[path = "Fixture/Setup.rs"]
pub mod Setup;

#[path = "Fixture/Write_Map.rs"]
pub mod Write_Map;

#[path = "Fixture/Write_RouteState.rs"]
pub mod Write_RouteState;

#[path = "Fixture/Write_RouteState_Rows.rs"]
pub mod Write_RouteState_Rows;
