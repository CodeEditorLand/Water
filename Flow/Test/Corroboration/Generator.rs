//! # Flow::Test::Corroboration::Generator: Generator tests

//! ## Contract
//!
//! - Declares `Generates_Rows_For_Observed_Surfaces_With_Policy`, `Falls_Back_To_Policy_Evidence`, `Missing_Policy_Leaves_Single_Source_Not_Independent`, `Corroboration_Is_Deterministic`, `Same_Family_Sources_Are_Not_Independent`, `Rows_Of_Rejects_Invalid_Independence`, `RouteState_Consumes_Generated_Corroboration`, `Missing_Inputs_Are_Refused`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Generates_Rows_For_Observed_Surfaces_With_Policy;
pub mod Falls_Back_To_Policy_Evidence;
pub mod Missing_Policy_Leaves_Single_Source_Not_Independent;
pub mod Corroboration_Is_Deterministic;
pub mod Same_Family_Sources_Are_Not_Independent;
pub mod Rows_Of_Rejects_Invalid_Independence;
pub mod RouteState_Consumes_Generated_Corroboration;
pub mod Missing_Inputs_Are_Refused;
