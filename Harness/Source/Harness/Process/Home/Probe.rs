//! # Harness::Harness::Process::Home::Probe: Probe
//!
//! ## Contract
//!
//! - Leaf `Probe` of `Harness::Harness::Process::Home`; the parent router
//!   contract applies.

/// The default probe addon built by `cargo build -p Addon` at the Land root:
/// `<Land>/Target/debug/probe.node`.
pub fn Fn() -> PathBuf {

	Land::Fn().join("Target").join("debug").join("probe.node")
}

use std::path::PathBuf;

use super::Land;
