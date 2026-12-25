//! # Flow::Test::Corroboration::Sources: Sources tests

//! ## Contract
//!
//! - Declares `Derives_Oracle_Source_From_Normalized_Test_Stem`,
//!   `Derives_Replay_Source_From_Diff_Surface`; each child owns its test.

//! ## Limits
//!
//! - Nothing at this level: declaration file.

#[path = "Sources/Derives_Oracle_Source_From_Normalized_Test_Stem.rs"]
pub mod Derives_Oracle_Source_From_Normalized_Test_Stem;

#[path = "Sources/Derives_Replay_Source_From_Diff_Surface.rs"]
pub mod Derives_Replay_Source_From_Diff_Surface;
