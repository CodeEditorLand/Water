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
//! - Per-target failures in `Multi` / `MultiDrain` / `Switch::Multi` never
//!   abort the batch: they are encoded per target via `Failure` (mechanism:
//!   `match` on each `Result`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own their
//!   contracts.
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

/// Loads the probe addon in a target and resumes the debugger.
pub mod Attach;

/// Evaluates a function and calls it with one argument.
pub mod Call;

/// Resolves, parses and connects to a target WebSocket.
pub mod Connect;

/// Drains the in-memory events of a target.
pub mod Drain;

/// Evaluates an expression over the socket.
pub mod Evaluate;

/// Encodes per-target failures without aborting a batch.
pub mod Failure;

/// Attaches to several targets concurrently.
pub mod Multi;

/// Drains several targets concurrently.
pub mod MultiDrain;

/// Parses a `ws://` URL into host, port and path.
pub mod Parse;

/// Reads frames until a text frame.
pub mod ReadText;

/// One CDP request/response round-trip.
pub mod Request;

/// Resolves a target to a `webSocketDebuggerUrl`.
pub mod Resolve;

/// Sends a pong frame.
pub mod SendPong;

/// Sends a text frame.
pub mod SendText;

/// Toggles the probe switch in one or many targets.
pub mod Switch;
