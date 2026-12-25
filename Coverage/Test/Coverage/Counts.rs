//! # Coverage::Test::Coverage::Counts: Counts tests

//! ## Contract
//!
//! - Declares `Counts_And_Gaps_With_Events`,
//!   `Harness_Drained_Events_Preferred_And_Normalized`,
//!   `Prefers_Schema_Symbols_Over_Dictionary_Surfaces`,
//!   `Observed_From_Tile_Receipts_When_No_Events`,
//!   `Deterministic_Output_Across_Runs`,
//!   `Parses_Editor_When_Schema_JSON_Is_Absent`,
//!   `Refuses_Missing_Map_And_Bad_Editor_And_Malformed_Events`; each child owns
//!   its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Counts/Counts_And_Gaps_With_Events.rs"]
pub mod Counts_And_Gaps_With_Events;

#[path = "Counts/Harness_Drained_Events_Preferred_And_Normalized.rs"]
pub mod Harness_Drained_Events_Preferred_And_Normalized;

#[path = "Counts/Prefers_Schema_Symbols_Over_Dictionary_Surfaces.rs"]
pub mod Prefers_Schema_Symbols_Over_Dictionary_Surfaces;

#[path = "Counts/Observed_From_Tile_Receipts_When_No_Events.rs"]
pub mod Observed_From_Tile_Receipts_When_No_Events;

#[path = "Counts/Deterministic_Output_Across_Runs.rs"]
pub mod Deterministic_Output_Across_Runs;

#[path = "Counts/Parses_Editor_When_Schema_JSON_Is_Absent.rs"]
pub mod Parses_Editor_When_Schema_JSON_Is_Absent;

#[path = "Counts/Refuses_Missing_Map_And_Bad_Editor_And_Malformed_Events.rs"]
pub mod Refuses_Missing_Map_And_Bad_Editor_And_Malformed_Events;
