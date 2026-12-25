//! # Schema::Test::Schema::Write: Write tests

//! ## Contract
//!
//! - Declares `Write_Schema_JSON`, `API_Params_Map`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Write/Write_Schema_JSON.rs"]
pub mod Write_Schema_JSON;

#[path = "Write/API_Params_Map.rs"]
pub mod API_Params_Map;
