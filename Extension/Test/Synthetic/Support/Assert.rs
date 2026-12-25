//! # LibraryExtension::Test::Synthetic::Support::Assert: Assert fixtures

//! ## Contract
//!
//! - Declares `Assert_Entry_Fields`, `Assert_Js_Parses`,
//!   `Register_Provider_Tokens`; each child owns its fixture.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Assert/Assert_Entry_Fields.rs"]
pub mod Assert_Entry_Fields;

#[path = "Assert/Assert_Js_Parses.rs"]
pub mod Assert_Js_Parses;

#[path = "Assert/Register_Provider_Tokens.rs"]
pub mod Register_Provider_Tokens;
