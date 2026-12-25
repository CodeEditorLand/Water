//! # Harness::Harness::ExtHost::Handshake::Contract::ListenTimeout: Listen Timeout
//!
//! ## Contract
//!
//! - Leaf `ListenTimeout` of `Harness::Harness::ExtHost::Handshake::Contract`;
//!   the parent router contract applies.

/// How long to wait for the server HTTP port.
pub(in crate::Harness::ExtHost::Handshake) const Const:Duration =
	Duration::from_secs(30);

use std::time::Duration;
