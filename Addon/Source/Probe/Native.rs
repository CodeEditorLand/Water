//! # Addon::Probe::Native: the C-ABI native hook sink
//!
//! ## Contract
//!
//! - `Record::Fn(Port, Args, Result, Error) -> Result<(), String>`: when
//!   `Events::Ring::Armed` is true, pushes a `Events::Record::Row::Struct` with
//!   zero duration, the process id, the `WATER_FLOW` (default `flow`) and an
//!   empty stack into the in-memory ring, forwards it to the live socket
//!   best-effort, and appends it to the open durable store.
//! - `WaterNativeRecord::Fn(Port, Args, Result, Error)`: `extern "C"` entry
//!   point for a patched Node C++ hook; reads C strings (null becomes empty),
//!   ignores every failure and never unwinds across the FFI boundary.
//! - `Read::Fn(Ptr)`: reads a nullable C string into an owned `String` (null
//!   becomes empty).
//! - `MUST` return `Ok(())` without recording when `Events::Ring::Armed` is
//!   false.
//! - Refuses a failed ring push or durable append by propagating the error
//!   string (mechanism: `Result` via `?`).
//!
//! ## Limits
//!
//! - `Record` does not bound the text; callers pass already bounded path or
//!   descriptor strings.
//! - `WaterNativeRecord` drops errors and has no JS stack, so native rows carry
//!   an empty stack.
//! - A durable append failure is reported after the row was already pushed to
//!   the ring and sent live; the call does not roll those back.

pub mod Flow;

pub mod Read;

pub mod Record;

pub mod WaterNativeRecord;

#[cfg(test)]
mod Tests;
