//! # Harness::Test::Harness::CDP: CDP tests

//! ## Contract
//!
//! - Declares `CDP_Splits_CDP_And_Renderer_Rows_With_Sorted_Targets_And_Digest`, `CDP_Write_Writes_Deterministic_Sidecar_File`, `CDP_Refuses_Malformed_Events`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "CDP/CDP_Splits_CDP_And_Renderer_Rows_With_Sorted_Targets_And_Digest.rs"]
pub mod CDP_Splits_CDP_And_Renderer_Rows_With_Sorted_Targets_And_Digest;

#[path = "CDP/CDP_Write_Writes_Deterministic_Sidecar_File.rs"]
pub mod CDP_Write_Writes_Deterministic_Sidecar_File;

#[path = "CDP/CDP_Refuses_Malformed_Events.rs"]
pub mod CDP_Refuses_Malformed_Events;
