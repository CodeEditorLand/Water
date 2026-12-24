//! # Reverse::Reverse::Artifact: reverse artifact paths and writer
//!
//! ## Contract
//!
//! - `Artifacts_Of::Fn(Artifacts)`: sorted reverse artifact paths relative to
//!   `WaterDir`.
//! - `Write_Artifacts::Fn(WaterDir, Artifacts, Observed, Emitted)`: writes
//!   every declared surface stub plus `Module.rs` and `Matrix.rs`.
//! - `Insert::Fn(Set, Name)`: inserts a non-empty exact name verbatim.

pub mod Artifacts_Of;

pub mod Insert;

pub mod Write_Artifacts;
