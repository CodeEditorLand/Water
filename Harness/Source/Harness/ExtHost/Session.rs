//! # Harness::Harness::ExtHost::Session: the live extension-host connection
//!
//! ## Contract
//!
//! - `Start::Fn` runs the connect/upgrade/auth/connectionType handshake and
//!   returns a `Contract::Session::Struct` whose background loop owns the
//!   socket.
//! - `Contract::Session::Struct::Activate` waits for `Initialized` (30 s) and
//!   sends `$initializeWorkspace`.
//! - `Session_Loop::Fn` acknowledges every incoming frame, answers
//!   `MainThread*` RPC requests with defaults, sends init data on `Ready` and
//!   configuration on `Initialized`.
//!
//! ## Limits
//!
//! - Keeps the connection alive only for the session's lifetime; dropping the
//!   `Session` aborts the task.
//! - Sends no further RPC beyond `$initializeWorkspace`; probe traffic goes
//!   through the inspector connection.

pub mod Contract;

pub mod Nonce;

pub mod Session_Loop;

pub mod Start;
