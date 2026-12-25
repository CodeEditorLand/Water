//! # Harness::Harness::Process::Supervisor::Drain::DrainPoll: Drain Poll
//!
//! ## Contract
//!
//! - Leaf `DrainPoll` of `Harness::Harness::Process::Supervisor::Drain`; the
//!   parent router contract applies.

/// Delay between drain polls.
pub(in crate::Harness::Process::Supervisor) const Const:Duration =
	Duration::from_millis(500);

use std::time::Duration;
