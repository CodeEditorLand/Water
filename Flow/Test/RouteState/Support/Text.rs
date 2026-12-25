//! # Flow::Test::RouteState::Support::Text: Text fixtures

//! ## Contract
//!
//! - Declares `Route_Count`, `Route_Total`, `Row`, `Route_Entry`; each child
//!   owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Text/Route_Count.rs"]
pub mod Route_Count;

#[path = "Text/Route_Total.rs"]
pub mod Route_Total;

#[path = "Text/Row.rs"]
pub mod Row;

#[path = "Text/Route_Entry.rs"]
pub mod Route_Entry;
