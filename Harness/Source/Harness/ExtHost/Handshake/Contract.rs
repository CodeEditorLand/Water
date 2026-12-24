//! # Harness::Harness::ExtHost::Handshake::Contract: handshake constants
//!
//! ## Contract
//!
//! - `ExtensionHost::Const`: `ConnectionType::ExtensionHost`.
//! - `ListenTimeout::Const`: how long to wait for the server HTTP port.
//! - `Poll::Const`: delay between server-port polls.
//! - `StepTimeout::Const`: per-step handshake timeout.
//! - `Key::Const`: fixed WebSocket nonce.

pub mod ExtensionHost;

pub mod Key;

pub mod ListenTimeout;

pub mod Poll;

pub mod StepTimeout;
