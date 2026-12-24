//! # Addon::Probe::Native::Record: record one native operation row
//!
//! ## Contract
//!
//! - `Fn(Port, Args, Result, Error) -> Result<(), String>`: when
//!   `Events::Ring::Armed` is true, pushes a `Events::Record::Row::Struct`
//!   with zero duration, the process id, the `WATER_FLOW` (default `flow`) and
//!   an empty stack into the in-memory ring, forwards it to the live socket
//!   best-effort, and appends it to the open durable store.
//! - `MUST` return `Ok(())` without recording when `Events::Ring::Armed` is
//!   false.
//! - Refuses a failed ring push or durable append by propagating the error
//!   string (mechanism: `Result` via `?`).
//!
//! ## Limits
//!
//! - Does not bound the text; callers pass already bounded path or descriptor
//!   strings.
//! - A durable append failure is reported after the row was already pushed to
//!   the ring and sent live; the call does not roll those back.

/// Records one native operation row into the ring, live socket, and durable
/// store when armed.
pub fn Fn(
	Port:&str,

	Args:&str,

	Result:&str,

	Error:bool,
) -> Result<(), String> {
	if !Events::Ring::Armed::Get::Fn() {
		return Ok(());
	}

	let Row = Events::Record::Row::Struct {
		Args:Args.to_string(),

		ArgsBytes:Args.len() as u64,

		DurationMS:0,

		Error,

		Flow:super::Flow::Fn(),

		PID:std::process::id() as u64,

		Port:Port.to_string(),

		Result:Result.to_string(),

		ResultBytes:Result.len() as u64,

		Stack:Vec::new(),
	};

	Events::Ring::Push::Fn(Row.clone())?;

	Events::Socket::Live::Send::Fn(&Row);

	crate::Store::Ledger::Record::Fn(Row)
}
