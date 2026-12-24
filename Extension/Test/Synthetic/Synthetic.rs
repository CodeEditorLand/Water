//! # LibraryExtension::Test::Synthetic::Synthetic: Synthetic tests

//! ## Contract
//!
//! - Declares `Generates_Exact_Method_Names_From_Schema`, `Fixture_Schema_Drives_Generated_Output`, `Synthetic_Build_Emits_API_JSON_From_Fixture_Schema`, `Synthetic_Emits_Comments_Controller_Call_Site_With_Disposal`, `Typed_Args_Are_Synthesized_From_Fixture_API_Map`, `FuzzAll_Runs_All_Surfaces_Sequentially_And_Deterministic`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Generates_Exact_Method_Names_From_Schema;
pub mod Fixture_Schema_Drives_Generated_Output;
pub mod Synthetic_Build_Emits_API_JSON_From_Fixture_Schema;
pub mod Synthetic_Emits_Comments_Controller_Call_Site_With_Disposal;
pub mod Typed_Args_Are_Synthesized_From_Fixture_API_Map;
pub mod FuzzAll_Runs_All_Surfaces_Sequentially_And_Deterministic;
