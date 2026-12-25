//! # Events::Socket::Live: the best-effort socket line protocol
//!
//! ## Contract
//!
//! - `Encode::Fn(PID:u32, Meta:&Meta::Struct, Row:&Row::Struct) -> String`:
//!   renders one newline-terminated JSON line carrying `pid`, the session
//!   metadata (`parser`, `path`, `revision`) and `row`.
//! - `Decode::Fn(Line:&str) -> Result<(u32, Meta::Struct, Row::Struct),
//!   String>`: parses one line back into its pid, metadata and row.
//! - `Meta::Fn() -> Meta::Struct`: the probe session metadata, with `Parser`
//!   `"probe"`, `Path` `"pid:<pid>"` and `Revision` `"1"`.
//! - `Send::Fn(Row:&Row::Struct)`: writes one encoded line to the unix socket
//!   named by `WATER_EVENTS_SOCK`; on non-unix it does nothing.
//! - `MUST NOT` fail or block the caller: a missing variable, a failed connect,
//!   a poisoned mutex or a failed write is dropped (mechanism: `let ...
//!   else`/`match`/`Option`).
//! - `MUST` reuse one connection per process and drop it after a failed write
//!   so the next call reconnects (mechanism:
//!   `OnceLock<Mutex<Option<UnixStream>>>`).
//! - Refuses `Decode` when the line is not JSON, `pid` is missing
//!   (`Live_PID_Missing`), `row` is missing (`Live_Row_Missing`), the metadata
//!   fails `Durable::Meta::From_Value`, or the row fails
//!   `Row::Struct::From_Value` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not guarantee delivery: the socket is non-blocking and a full send
//!   buffer loses the line.
//! - `Send` ignores a whitespace-only `WATER_EVENTS_SOCK` and never reports an
//!   error to the caller.
//! - `Decode` does not authenticate the sender; `pid` is whatever the line
//!   carries, and `Encode` fills it with `std::process::id()`.
//! - The supervisor side that decodes lines and appends them to its durable
//!   store lives in `Harness::Harness::Output::Live`, not here.

pub mod Decode;

pub mod Encode;

pub mod Meta;

pub mod Send;

#[cfg(unix)]
mod Send_Unix;
