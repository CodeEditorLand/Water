//! # Harness::Harness::Stage::Ready::Contract::Connect: Connect
//!
//! ## Contract
//!
//! - Leaf `Connect` of `Harness::Harness::Stage::Ready::Contract`; the parent router contract applies.

use std::time::Duration;

/// TCP connect probe budget per poll.
pub(in crate::Harness::Stage::Ready) const Const:Duration =
	Duration::from_millis(250);
