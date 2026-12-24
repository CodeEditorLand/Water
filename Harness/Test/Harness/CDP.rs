//! # Harness::Test::Harness::CDP: CDP tests

//! ## Contract
//!
//! - Declares `CDP_Splits_CDP_And_Renderer_Rows_With_Sorted_Targets_And_Digest`, `CDP_Write_Writes_Deterministic_Sidecar_File`, `CDP_Refuses_Malformed_Events`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub mod CDP_Splits_CDP_And_Renderer_Rows_With_Sorted_Targets_And_Digest;
pub mod CDP_Write_Writes_Deterministic_Sidecar_File;
pub mod CDP_Refuses_Malformed_Events;
