//! # Flow::Test::RouteState::Support::Fixture: Fixture fixtures

//! ## Contract
//!
//! - Declares `Write`, `Fixture`, `Promoted`, `Assert_Corroboration_Lost`; each
//!   child owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Fixture/Write.rs"]
pub mod Write;

#[path = "Fixture/Fixture.rs"]
pub mod Fixture;

#[path = "Fixture/Promoted.rs"]
pub mod Promoted;

#[path = "Fixture/Assert_Corroboration_Lost.rs"]
pub mod Assert_Corroboration_Lost;
