//! # Harness::Harness::Stage::Ready::Contract::ListTimeout: List Timeout
//!
//! ## Contract
//!
//! - Leaf `ListTimeout` of `Harness::Harness::Stage::Ready::Contract`; the
//!   parent router contract applies.

/// HTTP timeout for one `/json/list` request.
pub(in crate::Harness::Stage::Ready) const Const:Duration =
	Duration::from_secs(5);

use std::time::Duration;
