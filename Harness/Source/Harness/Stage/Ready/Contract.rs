//! # Harness::Harness::Stage::Ready::Contract: readiness timing constants
//!
//! ## Contract
//!
//! - `Timeout::Const`: how long the inspectors have to open after the spawn.
//! - `Poll::Const`: delay between readiness polls.
//! - `Connect::Const`: TCP connect probe budget per poll.
//! - `ListTimeout::Const`: HTTP timeout for one `/json/list` request.

pub mod Connect;

pub mod ListTimeout;

pub mod Poll;

pub mod Timeout;
