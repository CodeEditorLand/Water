//! # Flow::Flow::Support: fixpoint environment and ledger helpers
//!
//! ## Contract
//!
//! - `Live_Env` reports whether the optional live harness pass is requested
//!   (`WATER_FLOW_LIVE=1`).
//! - `Probe_Path` resolves and validates the probe addon path.
//! - `Live_Port` reads the live harness inspector port from `WATER_FLOW_PORT`
//!   (default 9231).
//! - `Events_Count` counts the drained events array of a harness output value.
//! - `Editor_Sources` resolves the Editor's two schema TypeScript sources.
//! - `Common_Of` finds the Land root above `WaterDir` and returns its
//!   `Element/Common`.
//! - `Counts_Of` reads the `counts` object of a JSON ledger.
//! - `Field` reads a numeric count field, defaulting to zero when absent.
//!
//! ## Limits
//!
//! - Helpers read the environment and ledgers only; they write nothing.

pub(in crate::Flow) mod Live_Env;

pub mod Probe_Path;

pub(in crate::Flow) mod Live_Port;

pub(in crate::Flow) mod Events_Count;

pub(in crate::Flow) mod Editor_Sources;

pub(in crate::Flow) mod Common_Of;

pub(in crate::Flow) mod Counts_Of;

pub(in crate::Flow) mod Field;
