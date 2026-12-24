//! # Flow::Test::RouteState::Corroboration: Corroboration tests

//! ## Contract
//!
//! - Declares `Corroboration_Marks_Observed_Rows_Corroborated`, `Corroboration_Disagreement_Stays_Gap`, `Corroboration_Requires_Independent_Observed_Sources`, `Corroboration_Rejects_Invalid_Independence`, `Malformed_Corroboration_Is_Refused`, `Corroboration_Is_Deterministic`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod Corroboration_Marks_Observed_Rows_Corroborated;
pub mod Corroboration_Disagreement_Stays_Gap;
pub mod Corroboration_Requires_Independent_Observed_Sources;
pub mod Corroboration_Rejects_Invalid_Independence;
pub mod Malformed_Corroboration_Is_Refused;
pub mod Corroboration_Is_Deterministic;
