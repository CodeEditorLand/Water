//! # Harness::Harness::ExtHost::Handshake: connect and authenticate to the server
//!
//! ## Contract
//!
//! - `Connect::Fn` waits up to 30 s for the server TCP port, polling every
//!   250 ms and refusing a server that exits first (`Server_Exited`).
//! - `Upgrade::Fn` sends the `skipWebSocketFrames=true` HTTP upgrade and
//!   requires a `101` response before returning the stream.
//! - `Send_Control::Fn` / `Read_Control::Fn` exchange JSON control frames,
//!   skipping non-control frames and refusing a body over 8 MiB.
//!
//! ## Limits
//!
//! - Each step is bounded by a 10 s timeout; it does not retry a failed step.
//! - Reads frames only for the handshake; the live loop lives in `Session`.

pub mod Connect;

pub mod Contract;

pub mod Read_Control;

pub mod Send_Control;

pub mod Upgrade;
