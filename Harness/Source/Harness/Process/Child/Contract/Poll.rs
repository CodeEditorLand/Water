//! # Harness::Harness::Process::Child::Contract::Poll: Poll
//!
//! ## Contract
//!
//! - Leaf `Poll` of `Harness::Harness::Process::Child::Contract`; the parent
//!   router contract applies.

/// Delay between `try_wait` polls during the grace period.
pub(in crate::Harness::Process::Child) const Const:Duration =
	Duration::from_millis(25);

use std::time::Duration;
