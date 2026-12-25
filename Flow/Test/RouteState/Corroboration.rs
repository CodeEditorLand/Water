//! # Flow::Test::RouteState::Corroboration: Corroboration tests

//! ## Contract
//!
//! - Declares `Corroboration_Marks_Observed_Rows_Corroborated`,
//!   `Corroboration_Disagreement_Stays_Gap`,
//!   `Corroboration_Requires_Independent_Observed_Sources`,
//!   `Corroboration_Rejects_Invalid_Independence`,
//!   `Malformed_Corroboration_Is_Refused`, `Corroboration_Is_Deterministic`;
//!   each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Corroboration/Corroboration_Marks_Observed_Rows_Corroborated.rs"]
pub mod Corroboration_Marks_Observed_Rows_Corroborated;

#[path = "Corroboration/Corroboration_Disagreement_Stays_Gap.rs"]
pub mod Corroboration_Disagreement_Stays_Gap;

#[path = "Corroboration/Corroboration_Requires_Independent_Observed_Sources.rs"]
pub mod Corroboration_Requires_Independent_Observed_Sources;

#[path = "Corroboration/Corroboration_Rejects_Invalid_Independence.rs"]
pub mod Corroboration_Rejects_Invalid_Independence;

#[path = "Corroboration/Malformed_Corroboration_Is_Refused.rs"]
pub mod Malformed_Corroboration_Is_Refused;

#[path = "Corroboration/Corroboration_Is_Deterministic.rs"]
pub mod Corroboration_Is_Deterministic;
