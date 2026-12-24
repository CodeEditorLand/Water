//! # Harness::Harness::Process::Supervisor::Drain::DrainPoll: Drain Poll
//!
//! ## Contract
//!
//! - Leaf `DrainPoll` of `Harness::Harness::Process::Supervisor::Drain`; the parent router contract applies.

use std::time::Duration;

/// Delay between drain polls.
pub(in crate::Harness::Process::Supervisor) const Const:Duration =
	Duration::from_millis(500);
