//! # Harness::Harness::Stage::Ready::Contract::Poll: Poll
//!
//! ## Contract
//!
//! - Leaf `Poll` of `Harness::Harness::Stage::Ready::Contract`; the parent
//!   router contract applies.

/// Delay between readiness polls.
pub(in crate::Harness::Stage::Ready) const Const:Duration =
	Duration::from_millis(250);

use std::time::Duration;
