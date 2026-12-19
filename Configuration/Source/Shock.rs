//! # Water::Shock: the probe from the outside (reverse)
//!
//! ## What this is
//!
//! Shock is Splash reversed: an external client attaches to a running
//! Node/V8 inspector (`--inspect`), resolves `webSocketDebuggerUrl` from
//! `/json/list`, performs the WebSocket handshake, loads the probe addon in
//! the target (`createRequire`), and drains the addon's in-memory events via
//! `Runtime.evaluate`. One file per concept: `Resolve`, `Parse`, `Handshake`,
//! `Connect`, `SendFrame`, `SendText`, `SendPong`, `ReadText`, `Evaluate`,
//! `Attach`, `Drain`, `Multi`, `MultiDrain`.
//!
//! ## What it refuses
//!
//! - No inspector endpoint or no `webSocketDebuggerUrl`: `No_Inspector_URL`.
//! - A refused handshake or closed socket: returned as `Err`.
//! - An inspector `error` or evaluation exception: `Inspector_Error` /
//!   `Exception`.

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

pub mod Attach;

pub mod Call;

pub mod Connect;

pub mod Drain;

pub mod Evaluate;

pub mod Handshake;

pub mod Multi;

pub mod MultiDrain;

pub mod Parse;

pub mod ReadText;

pub mod Resolve;

pub mod SendFrame;

pub mod SendPong;

pub mod SendText;

pub mod Switch;
