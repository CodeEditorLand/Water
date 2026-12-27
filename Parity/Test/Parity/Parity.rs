//! # Parity::Test::Parity::Parity: Parity tests

//! ## Contract
//!
//! - Declares `Classifies_Match_Mismatch_And_Unexercised`,
//!   `Interface_Fields_Are_Not_Declared_Surfaces`,
//!   `Dictionary_Aliases_Are_Excluded_From_Declared`,
//!   `Expected_Failures_Are_Classified_Separately`,
//!   `Deterministic_Output_Across_Runs`,
//!   `Receipts_Record_Present_Digests_And_Counts`,
//!   `Receipts_Only_Include_Present_Files`,
//!   `Prefers_Harness_Events_And_Falls_Back_To_Root_Events`,
//!   `Refuses_Missing_Inputs_And_Invalid_Artifacts`,
//!   `Refuses_Wrong_Typed_Policy_And_Scenario_Ledgers`; each child owns its
//!   test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Parity/Classifies_Match_Mismatch_And_Unexercised.rs"]
pub mod Classifies_Match_Mismatch_And_Unexercised;

#[path = "Parity/Interface_Fields_Are_Not_Declared_Surfaces.rs"]
pub mod Interface_Fields_Are_Not_Declared_Surfaces;

#[path = "Parity/Dictionary_Aliases_Are_Excluded_From_Declared.rs"]
pub mod Dictionary_Aliases_Are_Excluded_From_Declared;

#[path = "Parity/Expected_Failures_Are_Classified_Separately.rs"]
pub mod Expected_Failures_Are_Classified_Separately;

#[path = "Parity/Deterministic_Output_Across_Runs.rs"]
pub mod Deterministic_Output_Across_Runs;

#[path = "Parity/Receipts_Record_Present_Digests_And_Counts.rs"]
pub mod Receipts_Record_Present_Digests_And_Counts;

#[path = "Parity/Receipts_Only_Include_Present_Files.rs"]
pub mod Receipts_Only_Include_Present_Files;

#[path = "Parity/Prefers_Harness_Events_And_Falls_Back_To_Root_Events.rs"]
pub mod Prefers_Harness_Events_And_Falls_Back_To_Root_Events;

#[path = "Parity/Refuses_Missing_Inputs_And_Invalid_Artifacts.rs"]
pub mod Refuses_Missing_Inputs_And_Invalid_Artifacts;

#[path = "Parity/Refuses_Wrong_Typed_Policy_And_Scenario_Ledgers.rs"]
pub mod Refuses_Wrong_Typed_Policy_And_Scenario_Ledgers;
