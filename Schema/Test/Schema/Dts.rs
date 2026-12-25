//! # Schema::Test::Schema::Dts: Dts tests

//! ## Contract
//!
//! - Declares `Parse_VSCode_Dts_API`, `Parse_Real_VSCode_Dts_Types`,
//!   `Parse_VSCode_Dts_Types_Fixture`, `Parse_VSCode_Dts_Fixture`,
//!   `Missing_VSCode_Dts_Refused`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Dts/Parse_VSCode_Dts_API.rs"]
pub mod Parse_VSCode_Dts_API;

#[path = "Dts/Parse_Real_VSCode_Dts_Types.rs"]
pub mod Parse_Real_VSCode_Dts_Types;

#[path = "Dts/Parse_VSCode_Dts_Types_Fixture.rs"]
pub mod Parse_VSCode_Dts_Types_Fixture;

#[path = "Dts/Parse_VSCode_Dts_Fixture.rs"]
pub mod Parse_VSCode_Dts_Fixture;

#[path = "Dts/Missing_VSCode_Dts_Refused.rs"]
pub mod Missing_VSCode_Dts_Refused;
