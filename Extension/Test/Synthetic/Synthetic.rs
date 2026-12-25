//! # LibraryExtension::Test::Synthetic::Synthetic: Synthetic tests

//! ## Contract
//!
//! - Declares `Generates_Exact_Method_Names_From_Schema`,
//!   `Fixture_Schema_Drives_Generated_Output`,
//!   `Synthetic_Build_Emits_API_JSON_From_Fixture_Schema`,
//!   `Synthetic_Emits_Comments_Controller_Call_Site_With_Disposal`,
//!   `Typed_Args_Are_Synthesized_From_Fixture_API_Map`,
//!   `FuzzAll_Runs_All_Surfaces_Sequentially_And_Deterministic`; each child
//!   owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Synthetic/Generates_Exact_Method_Names_From_Schema.rs"]
pub mod Generates_Exact_Method_Names_From_Schema;

#[path = "Synthetic/Fixture_Schema_Drives_Generated_Output.rs"]
pub mod Fixture_Schema_Drives_Generated_Output;

#[path = "Synthetic/Synthetic_Build_Emits_API_JSON_From_Fixture_Schema.rs"]
pub mod Synthetic_Build_Emits_API_JSON_From_Fixture_Schema;

#[path = "Synthetic/Synthetic_Emits_Comments_Controller_Call_Site_With_Disposal.rs"]
pub mod Synthetic_Emits_Comments_Controller_Call_Site_With_Disposal;

#[path = "Synthetic/Typed_Args_Are_Synthesized_From_Fixture_API_Map.rs"]
pub mod Typed_Args_Are_Synthesized_From_Fixture_API_Map;

#[path = "Synthetic/FuzzAll_Runs_All_Surfaces_Sequentially_And_Deterministic.rs"]
pub mod FuzzAll_Runs_All_Surfaces_Sequentially_And_Deterministic;
