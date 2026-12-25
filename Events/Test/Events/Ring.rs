//! # Events::Test::Events::Ring: Ring tests

//! ## Contract
//!
//! - Declares `In_Memory_Ring_Is_The_Fallback_Without_Store`,
//!   `Live_Line_Roundtrips_Pid_Meta_And_Row`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Ring/In_Memory_Ring_Is_The_Fallback_Without_Store.rs"]
pub mod In_Memory_Ring_Is_The_Fallback_Without_Store;

#[path = "Ring/Live_Line_Roundtrips_Pid_Meta_And_Row.rs"]
pub mod Live_Line_Roundtrips_Pid_Meta_And_Row;
