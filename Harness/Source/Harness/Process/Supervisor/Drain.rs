//! # Harness::Harness::Process::Supervisor::Drain: drain timing and outcomes
//!
//! ## Contract
//!
//! - `Quiet::Const`: how long the drain keeps waiting after the last new event
//!   arrives.
//! - `DrainTimeout::Const`: upper bound on waiting for activated extensions to
//!   produce events.
//! - `DrainPoll::Const`: delay between drain polls.
//! - `Drain_Until::Fn(Target)`: drains every target until events arrive and
//!   then go quiet.
//! - `Check_Outcomes::Fn(Label, Pairs)`: refuses a batch where any target
//!   reported `Error:<message>`.

pub mod Check_Outcomes;

pub mod DrainPoll;

pub mod DrainTimeout;

pub mod Drain_Until;

pub mod Quiet;
