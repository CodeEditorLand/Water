//! # Harness::Harness::ExtHost::Handshake::Contract::StepTimeout: Step Timeout
//!
//! ## Contract
//!
//! - Leaf `StepTimeout` of `Harness::Harness::ExtHost::Handshake::Contract`;
//!   the parent router contract applies.

/// Per-step handshake timeout.
pub(in crate::Harness::ExtHost::Handshake) const Const:Duration =
	Duration::from_secs(10);

use std::time::Duration;
