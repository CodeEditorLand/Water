//! # Harness::Harness::ExtHost::Session::Contract: session command and connection
//!
//! ## Contract
//!
//! - `Command::Enum`: a request the harness sends over the extension-host
//!   connection.
//! - `Session::Struct`: the live extension-host connection; keeps the socket
//!   open until dropped.

pub mod Command;

pub mod Session;
