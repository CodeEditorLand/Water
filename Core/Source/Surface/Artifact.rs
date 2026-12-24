//! # Core::Surface::Artifact: shared identity table artifacts
//!
//! ## Contract
//!
//! - `Entry::Struct`: the single row shape emitted to Rust, TypeScript and
//!   JSON.
//! - `Load::Fn(Path)`: reads `SurfaceTable.json` and returns rows sorted by
//!   `ID`.
//! - `Rows::Fn(Model, Dictionary)`: derives the sorted shared identity rows.
//! - `Table::Fn(WaterDir)`: generates the shared Rust, TypeScript and JSON
//!   identity table.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Entry;

pub mod Load;

pub mod Rows;

pub mod Table;
