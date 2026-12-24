//! # Harness::Harness::ExtHost::Handshake::Contract::ListenTimeout: Listen Timeout
//!
//! ## Contract
//!
//! - Leaf `ListenTimeout` of `Harness::Harness::ExtHost::Handshake::Contract`; the parent router contract applies.

use std::time::Duration;

/// How long to wait for the server HTTP port.
pub(in crate::Harness::ExtHost::Handshake) const Const:Duration =
	Duration::from_secs(30);
