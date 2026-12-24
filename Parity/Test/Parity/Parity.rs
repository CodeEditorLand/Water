//! # Parity::Test::Parity::Parity: Parity tests

//! ## Contract
//!
//! - Declares `Classifies_Match_Mismatch_And_Unexercised`, `Interface_Fields_Are_Not_Declared_Surfaces`, `Dictionary_Aliases_Are_Excluded_From_Declared`, `Expected_Failures_Are_Classified_Separately`, `Deterministic_Output_Across_Runs`, `Receipts_Record_Present_Digests_And_Counts`, `Receipts_Only_Include_Present_Files`, `Prefers_Harness_Events_And_Falls_Back_To_Root_Events`, `Refuses_Missing_Inputs_And_Invalid_Artifacts`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Classifies_Match_Mismatch_And_Unexercised;
pub mod Interface_Fields_Are_Not_Declared_Surfaces;
pub mod Dictionary_Aliases_Are_Excluded_From_Declared;
pub mod Expected_Failures_Are_Classified_Separately;
pub mod Deterministic_Output_Across_Runs;
pub mod Receipts_Record_Present_Digests_And_Counts;
pub mod Receipts_Only_Include_Present_Files;
pub mod Prefers_Harness_Events_And_Falls_Back_To_Root_Events;
pub mod Refuses_Missing_Inputs_And_Invalid_Artifacts;
