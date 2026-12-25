//! # Harness::Harness::Process::Supervisor::Drain::DrainTimeout: Drain Timeout
//!
//! ## Contract
//!
//! - Leaf `DrainTimeout` of `Harness::Harness::Process::Supervisor::Drain`; the
//!   parent router contract applies.

/// Upper bound on waiting for activated extensions to produce events.
pub(in crate::Harness::Process::Supervisor) const Const:Duration =
	Duration::from_secs(25);

use std::time::Duration;
