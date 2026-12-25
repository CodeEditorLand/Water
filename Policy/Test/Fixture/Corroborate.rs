//! # Policy::Test::Fixture::Corroborate: Corroborate tests

//! ## Contract
//!
//! - Declares `Corroborate_Collects_Sorted_Spanned_Evidence`,
//!   `Policy_Writes_Corroboration_Evidence`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Corroborate/Corroborate_Collects_Sorted_Spanned_Evidence.rs"]
pub mod Corroborate_Collects_Sorted_Spanned_Evidence;

#[path = "Corroborate/Policy_Writes_Corroboration_Evidence.rs"]
pub mod Policy_Writes_Corroboration_Evidence;
