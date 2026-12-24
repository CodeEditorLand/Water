//! # Harness::Harness::Process::Supervisor::Stage: launch and post-launch stages
//!
//! ## Contract
//!
//! - `Server_Cache::Fn(WaterDir)`: builds or reuses Rest's custom server tree
//!   and resolves its entry.
//! - `Inspector_Ports::Fn(Port)`: allocates the server port and the distinct
//!   extension-host inspector port.
//! - `Finish::Fn(Outcome, Stopped, Captured)`: combines the post-launch
//!   outcome, child stop and log capture results.
//! - `Run::Fn(...)`: the post-launch stages: resolve, attach, switch on,
//!   activate, drain, merge.

pub mod Finish;

pub mod Inspector_Ports;

pub mod Run;

pub mod Server_Cache;
