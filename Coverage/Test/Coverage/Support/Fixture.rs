//! # Coverage::Test::Coverage::Support::Fixture: Fixture fixtures

//! ## Contract
//!
//! - Declares `Write_Generated`, `Write_Events`, `Write_Events_Harness`,
//!   `Write_Unobservable`, `Write_Policy`; each child owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Fixture/Write_Generated.rs"]
pub mod Write_Generated;

#[path = "Fixture/Write_Events.rs"]
pub mod Write_Events;

#[path = "Fixture/Write_Events_Harness.rs"]
pub mod Write_Events_Harness;

#[path = "Fixture/Write_Unobservable.rs"]
pub mod Write_Unobservable;

#[path = "Fixture/Write_Policy.rs"]
pub mod Write_Policy;
