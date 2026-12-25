//! # Schema::Test::Schema::Parse: Parse tests

//! ## Contract
//!
//! - Declares `Parse_Real_VSCode_Files`, `Parse_Fixture_Near_Duplicates`,
//!   `Missing_Interface_Refused`, `Missing_Languages_Refused`; each child owns
//!   its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Parse/Parse_Real_VSCode_Files.rs"]
pub mod Parse_Real_VSCode_Files;

#[path = "Parse/Parse_Fixture_Near_Duplicates.rs"]
pub mod Parse_Fixture_Near_Duplicates;

#[path = "Parse/Missing_Interface_Refused.rs"]
pub mod Missing_Interface_Refused;

#[path = "Parse/Missing_Languages_Refused.rs"]
pub mod Missing_Languages_Refused;
