//! # Coverage::Test::Coverage::Support::Fixture: Fixture fixtures

//! ## Contract
//!
//! - Declares `Write_Generated`, `Write_Events`, `Write_Events_Harness`, `Write_Unobservable`, `Write_Policy`; each child owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Write_Generated;
pub mod Write_Events;
pub mod Write_Events_Harness;
pub mod Write_Unobservable;
pub mod Write_Policy;
