//! # Coverage::Test::Coverage::Support::Text: Text fixtures

//! ## Contract
//!
//! - Declares `Strings`, `Sorted`, `Write_Closed_Route`; each child owns its
//!   fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Text/Strings.rs"]
pub mod Strings;

#[path = "Text/Sorted.rs"]
pub mod Sorted;

#[path = "Text/Write_Closed_Route.rs"]
pub mod Write_Closed_Route;
