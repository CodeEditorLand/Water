//! # Parity::Test::Parity::Differential: Differential tests

//! ## Contract
//!
//! - Declares `Differential_Receipt_Records_Seeds_Digests_And_Counts`,
//!   `Differential_Samples_Bounded_Seeded_Cases_And_Classifies_Diffs`; each
//!   child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Differential/Differential_Receipt_Records_Seeds_Digests_And_Counts.rs"]
pub mod Differential_Receipt_Records_Seeds_Digests_And_Counts;

#[path = "Differential/Differential_Samples_Bounded_Seeded_Cases_And_Classifies_Diffs.rs"]
pub mod Differential_Samples_Bounded_Seeded_Cases_And_Classifies_Diffs;
