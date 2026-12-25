//! # Harness::Harness::Stage::Ready::Inspector: inspector addresses and targets
//!
//! ## Contract
//!
//! - `Address::Fn(Port)`: the inspector address for `Port`.
//! - `Filter::Fn(Value)`: keeps only `node` targets with a non-empty
//!   `webSocketDebuggerUrl`.
//! - `Target::Fn(Address)`: fetches and filters `/json/list` from one
//!   inspector.
//! - `Fn::Fn(Port, ExtPort, Process)`: waits for the inspectors and returns
//!   their `ws://` debugger URLs (main first).

pub mod Address;

pub mod Filter;

pub mod Fn;

pub mod Target;
