//! # Harness::Harness::ExtHost::Frame: VS Code IPC protocol frames
//!
//! ## Contract
//!
//! - `Codec::Frame::Fn` encodes the 13-byte `PersistentProtocol` header (type,
//!   id, ack, length) followed by the body; `Codec::Control_Frame::Fn` uses
//!   type `2`.
//! - `Codec::Take_Frames::Fn` drains every complete frame from `Buffer` and
//!   refuses a frame over 16 MiB.
//! - Incomplete headers or bodies stay in the buffer for the next read.
//!
//! ## Limits
//!
//! - Encodes and splits frames only; it does not interpret message payloads.
//! - No length prefix beyond the protocol's own 32-bit field.

pub mod Codec;

pub mod Contract;
