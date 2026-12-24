//! # Harness::Harness::Process::Child::Contract: child stop timing constants
//!
//! ## Contract
//!
//! - `Grace::Const`: how long `Stop` waits after `SIGTERM` before sending
//!   `SIGKILL`.
//! - `Poll::Const`: delay between `try_wait` polls during the grace period.

pub mod Grace;

pub mod Poll;
