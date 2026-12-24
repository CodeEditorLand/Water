//! # Parity::Parity::Oracle::Execution: bounded-run execution summary readers
//!
//! ## Contract
//!
//! - `Execution_Summary::Fn(Path)`: reads an optional
//!   `<WaterDir>/OracleExecution.json` bounded-run receipt and returns a
//!   deterministic summary.
//! - `Execution_Count::Fn`, `Required_Text::Fn`, `Required_Count::Fn`,
//!   `Optional_Digest::Fn`: summary field and digest readers.

pub mod Execution_Count;

pub mod Execution_Summary;

pub mod Optional_Digest;

pub mod Required_Count;

pub mod Required_Text;
