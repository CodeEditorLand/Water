//! # Shock::Probe: probe attachment, evaluation, drain and switch toggles
//!
//! ## Contract
//!
//! - `Attach` attaches to the probe target.
//! - `Call` invokes a compiled script function on the target.
//! - `Drain` drains recorded events from the target.
//! - `Evaluate` evaluates one expression on the target.
//! - `Switch` toggles the probe switch on or off (`Fn::Fn` for one target,
//!   `Multi::Fn` for a concurrent batch, with the shared `ValidateMode::Fn`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Attach;

pub mod Call;

pub mod Drain;

pub mod Evaluate;

pub mod Switch;
