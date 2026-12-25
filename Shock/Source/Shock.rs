//! # Shock::Shock: the probe from the outside (reverse)
//!
//! ## Contract
//!
//! - Declares one module per concept: `Resolve`, `Parse`, `Connect`,
//!   `SendText`, `SendPong`, `ReadText`, `Request`, `Evaluate`, `Call`,
//!   `Attach`, `Drain`, `Multi`, `MultiDrain`, `Switch`, `Failure`.
//! - `MUST` resolve `webSocketDebuggerUrl` from `/json/list` with `reqwest`,
//!   connect with `tokio-tungstenite` (handshake and framing owned by the
//!   crate) and drive the inspector through `Runtime.evaluate` /
//!   `Runtime.callFunctionOn`.
//! - Refuses a target with no inspector endpoint or no `webSocketDebuggerUrl`
//!   (`No_Inspector_URL`; mechanism: `Result`).
//! - Refuses a refused connection, closed socket or stalled peer (mechanism:
//!   `Result`; `Timeout` when a resolve, connect or request timeout elapses).
//! - Refuses an inspector `error` or evaluation exception (`Inspector_Error`,
//!   `Evaluate_Exception`, `Call_Exception`; mechanism: `Result`).
//! - Per-target failures in `Multi` / `MultiDrain` / `Switch::Multi::Fn` never
//!   abort the batch: they are encoded per target via `Failure` (mechanism:
//!   `match` on each `Result`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own their contracts.
//! - Per-target failure encoding is a string convention (`Error:<message>` or
//!   `{"error":"<message>"}`), not a typed error.
//!
//! Schema index: declaration file; children own their contracts.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

/// WebSocket resolution, framing and one CDP request round-trip.
pub mod Protocol;

/// Probe attachment, evaluation, drain and switch toggles.
pub mod Probe;

/// Per-target failure encoding and multi-target batches.
pub mod Batch;

pub use Batch::{Failure, Multi, MultiDrain};
pub use Probe::{Attach, Call, Drain, Evaluate, Switch};
pub use Protocol::{
	Connect,
	Parse,
	ReadText,
	Request,
	Resolve,
	SendPong,
	SendText,
};
