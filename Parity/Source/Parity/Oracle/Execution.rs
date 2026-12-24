//! # Parity::Parity::Oracle::Execution: bounded-run execution summary readers
//!
//! ## Contract
//!
//! - `Execution_Summary::Fn(Path)`: reads an optional
//!   `<WaterDir>/OracleExecution.json` bounded-run receipt and returns a
//!   deterministic summary.
//! - `Execution_Count::Fn`, `Required_Text::Fn`, `Required_Count::Fn`,
//!   `Optional_Digest::Fn`: summary field and digest readers.

#[path = "Execution/Execution_Count.rs"]
pub mod Execution_Count;

#[path = "Execution/Execution_Summary.rs"]
pub mod Execution_Summary;

#[path = "Execution/Optional_Digest.rs"]
pub mod Optional_Digest;

#[path = "Execution/Required_Count.rs"]
pub mod Required_Count;

#[path = "Execution/Required_Text.rs"]
pub mod Required_Text;
