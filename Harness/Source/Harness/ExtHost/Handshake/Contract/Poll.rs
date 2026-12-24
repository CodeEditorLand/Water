//! # Harness::Harness::ExtHost::Handshake::Contract::Poll: Poll
//!
//! ## Contract
//!
//! - Leaf `Poll` of `Harness::Harness::ExtHost::Handshake::Contract`; the parent router contract applies.

use std::time::Duration;

/// Delay between server-port polls.
pub(in crate::Harness::ExtHost::Handshake) const Const:Duration =
	Duration::from_millis(250);
