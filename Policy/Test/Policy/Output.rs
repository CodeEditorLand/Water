//! # Policy::Test::Policy::Output: Output tests

//! ## Contract
//!
//! - Declares `DeterminismByteIdentical`,
//!   `CorroborationEvidenceFromEditorTests`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Output/DeterminismByteIdentical.rs"]
pub mod DeterminismByteIdentical;

#[path = "Output/CorroborationEvidenceFromEditorTests.rs"]
pub mod CorroborationEvidenceFromEditorTests;
