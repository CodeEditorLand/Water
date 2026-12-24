//! # Flow::Flow::Entry: fixpoint entry points
//!
//! ## Contract
//!
//! - `Fn(Editor, WaterDir, MaxPasses) -> Result<Value, String>`: runs the
//!   offline fixpoint passes (`WATER_FLOW_LIVE=1` still opts into the live
//!   harness), writes `<WaterDir>/Flow.json`, and returns the written JSON
//!   value.
//! - `Live(Editor, WaterDir, MaxPasses) -> Result<Value, String>`: forces the
//!   live harness inside every pass.
//! - `Live_Probe(Editor, WaterDir, MaxPasses, Given) -> Result<Value, String>`:
//!   live flow with an explicit probe-path input.
//!
//! ## Limits
//!
//! - `Live_Probe`'s `Given` probe path is validated but not forwarded; the
//!   harness resolves `WATER_PROBE_PATH` from the process environment.

pub mod Fn;

pub mod Live;

pub mod Live_Probe;
