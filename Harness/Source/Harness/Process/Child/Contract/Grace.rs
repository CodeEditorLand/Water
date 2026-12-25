//! # Harness::Harness::Process::Child::Contract::Grace: Grace
//!
//! ## Contract
//!
//! - Leaf `Grace` of `Harness::Harness::Process::Child::Contract`; the parent
//!   router contract applies.

/// How long `Stop` waits after `SIGTERM` before sending `SIGKILL`.
pub(in crate::Harness::Process::Child) const Const:Duration =
	Duration::from_secs(2);

use std::time::Duration;
