//! # Harness::Harness::Process::Supervisor::Drain::Quiet: Quiet
//!
//! ## Contract
//!
//! - Leaf `Quiet` of `Harness::Harness::Process::Supervisor::Drain`; the parent router contract applies.

use std::time::Duration;

/// How long the drain keeps waiting after the last new event arrives.
pub(in crate::Harness::Process::Supervisor) const Const:Duration =
	Duration::from_secs(2);
