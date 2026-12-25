//! # Schema::Test::Schema::Protocol: Protocol tests

//! ## Contract
//!
//! - Declares `Parse_Real_Protocol_Channels`,
//!   `Parse_Real_Protocol_Rich_Signatures`, `Inventory_Shape_Signatures`,
//!   `Parse_Protocol_Fixture_Flags_And_Aliases`,
//!   `Protocol_Refusals_Name_Missing_Parts`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Protocol/Parse_Real_Protocol_Channels.rs"]
pub mod Parse_Real_Protocol_Channels;

#[path = "Protocol/Parse_Real_Protocol_Rich_Signatures.rs"]
pub mod Parse_Real_Protocol_Rich_Signatures;

#[path = "Protocol/Inventory_Shape_Signatures.rs"]
pub mod Inventory_Shape_Signatures;

#[path = "Protocol/Parse_Protocol_Fixture_Flags_And_Aliases.rs"]
pub mod Parse_Protocol_Fixture_Flags_And_Aliases;

#[path = "Protocol/Protocol_Refusals_Name_Missing_Parts.rs"]
pub mod Protocol_Refusals_Name_Missing_Parts;
