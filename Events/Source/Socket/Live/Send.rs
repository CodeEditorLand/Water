//! # Events::Socket::Live::Send: write one row to the live socket
//!
//! ## Contract
//!
//! - `Fn(Row:&Row::Struct)`: writes one encoded line to the unix socket named
//!   by `WATER_EVENTS_SOCK`; on non-unix it does nothing.
//! - `MUST NOT` fail or block the caller: a missing variable, a failed connect,
//!   a poisoned mutex or a failed write is dropped.
//!
//! ## Limits
//!
//! - Does not guarantee delivery: the socket is non-blocking and a full send
//!   buffer loses the line.
//! - Ignores a whitespace-only `WATER_EVENTS_SOCK` and never reports an error
//!   to the caller.

/// Writes one row to `WATER_EVENTS_SOCK` when set; non-blocking and
/// best-effort, never fails the caller. Does nothing off unix.
pub fn Fn(Row:&crate::Record::Row::Struct) {

	#[cfg(unix)]
	{
		super::Send_Unix::Fn(Row);
	}

	#[cfg(not(unix))]
	{
		let _ = Row;
	}
}
