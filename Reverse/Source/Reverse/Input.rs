//! # Reverse::Reverse::Input: observed and emitted surface readers
//!
//! ## Contract
//!
//! - `Observed_Of::Fn(WaterDir, Schema, Dictionary)`: observed normalized
//!   surfaces and raw unmatched ports from the events file.
//! - `Emitted_Of::Fn(WaterDir, Schema, Dictionary)`: emitted surfaces from
//!   exact `Map/Mountain.json` rows.

pub mod Emitted_Of;

pub mod Observed_Of;
