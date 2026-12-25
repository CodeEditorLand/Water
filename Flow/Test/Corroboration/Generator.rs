//! # Flow::Test::Corroboration::Generator: Generator tests

//! ## Contract
//!
//! - Declares `Generates_Rows_For_Observed_Surfaces_With_Policy`,
//!   `Falls_Back_To_Policy_Evidence`,
//!   `Missing_Policy_Leaves_Single_Source_Not_Independent`,
//!   `Corroboration_Is_Deterministic`,
//!   `Same_Family_Sources_Are_Not_Independent`,
//!   `Rows_Of_Rejects_Invalid_Independence`,
//!   `RouteState_Consumes_Generated_Corroboration`,
//!   `Missing_Inputs_Are_Refused`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Generator/Generates_Rows_For_Observed_Surfaces_With_Policy.rs"]
pub mod Generates_Rows_For_Observed_Surfaces_With_Policy;

#[path = "Generator/Falls_Back_To_Policy_Evidence.rs"]
pub mod Falls_Back_To_Policy_Evidence;

#[path = "Generator/Missing_Policy_Leaves_Single_Source_Not_Independent.rs"]
pub mod Missing_Policy_Leaves_Single_Source_Not_Independent;

#[path = "Generator/Corroboration_Is_Deterministic.rs"]
pub mod Corroboration_Is_Deterministic;

#[path = "Generator/Same_Family_Sources_Are_Not_Independent.rs"]
pub mod Same_Family_Sources_Are_Not_Independent;

#[path = "Generator/Rows_Of_Rejects_Invalid_Independence.rs"]
pub mod Rows_Of_Rejects_Invalid_Independence;

#[path = "Generator/RouteState_Consumes_Generated_Corroboration.rs"]
pub mod RouteState_Consumes_Generated_Corroboration;

#[path = "Generator/Missing_Inputs_Are_Refused.rs"]
pub mod Missing_Inputs_Are_Refused;
