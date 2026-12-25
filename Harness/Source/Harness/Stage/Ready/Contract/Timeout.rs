//! # Harness::Harness::Stage::Ready::Contract::Timeout: Timeout
//!
//! ## Contract
//!
//! - Leaf `Timeout` of `Harness::Harness::Stage::Ready::Contract`; the parent
//!   router contract applies.

/// How long the inspectors have to open after the spawn.
pub(in crate::Harness::Stage::Ready) const Const:Duration =
	Duration::from_secs(30);

use std::time::Duration;
