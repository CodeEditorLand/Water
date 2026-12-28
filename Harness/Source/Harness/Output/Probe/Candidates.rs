//! # Harness::Harness::Output::Probe::Candidates: Candidates
//!
//! ## Contract
//!
//! - Leaf `Candidates` of `Harness::Harness::Output::Probe`; the parent router
//!   contract applies.

/// Candidate addon paths in priority order, including the Land default.
pub fn Fn(WaterDir:&Path) -> Vec<PathBuf> {

	vec![
		WaterDir.join("probe.node"),

		WaterDir.join("debug").join("probe.node"),

		Home::Probe::Fn(),
	]
}

use std::path::{Path, PathBuf};

use crate::Harness::Process::Home;
