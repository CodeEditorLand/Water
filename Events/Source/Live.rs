//! # Events::Live: the best-effort socket line protocol
//!
//! ## Contract
//!
//! - `Encode(PID:u32, Meta:&crate::Durable::Meta, Row:&crate::Row::Struct) ->
//!   String`: renders one newline-terminated JSON line carrying `pid`, the
//!   session metadata (`parser`, `path`, `revision`) and `row`.
//! - `Decode(Line:&str) -> Result<(u32, crate::Durable::Meta,
//!   crate::Row::Struct), String>`: parses one line back into its pid, metadata
//!   and row.
//! - `Meta() -> crate::Durable::Meta`: the probe session metadata, with
//!   `Parser` `"probe"`, `Path` `"pid:<pid>"` and `Revision` `"1"`.
//! - `Send(Row:&crate::Row::Struct)`: writes one encoded line to the unix
//!   socket named by `WATER_EVENTS_SOCK`; on non-unix it does nothing.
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
//!   store lives in `Harness::Harness::Live`, not here.

/// Encodes one live line (with trailing newline).
pub fn Encode(
	PID:u32,

	Meta:&crate::Durable::Meta,

	Row:&crate::Row::Struct,
) -> String {

	let Value = serde_json::json!({
		"parser": Meta.Parser,
		"path": Meta.Path,
		"pid": PID,
		"revision": Meta.Revision,
		"row": Row.To_Value()
	});

	format!("{}\n", Value)
}

/// Decodes one live line into `(pid, meta, row)`.
///
/// # Errors
///
/// Returns `Live_PID_Missing` or `Live_Row_Missing`, the JSON parse error
/// text, or the error text of `Durable::Meta::From_Value` /
/// `Row::Struct::From_Value`.
pub fn Decode(
	Line:&str,
) -> Result<(u32, crate::Durable::Meta, crate::Row::Struct), String> {

	let Value:serde_json::Value =
		serde_json::from_str(Line).map_err(|Error| Error.to_string())?;

	let PID = Value
		.get("pid")
		.and_then(|Item| Item.as_u64())
		.ok_or_else(|| "Live_PID_Missing".to_string())? as u32;

	let Meta = crate::Durable::Meta::From_Value(&Value)?;

	let Row_Value =
		Value.get("row").ok_or_else(|| "Live_Row_Missing".to_string())?;

	let Row = crate::Row::Struct::From_Value(Row_Value)?;

	Ok((PID, Meta, Row))
}

/// The session metadata a probe process announces on its live lines.
pub fn Meta() -> crate::Durable::Meta {

	let PID = std::process::id();

	crate::Durable::Meta {
		Parser:"probe".to_string(),

		Path:format!("pid:{}", PID),

		Revision:"1".to_string(),
	}
}

/// Writes one row to `WATER_EVENTS_SOCK` when set; non-blocking and
/// best-effort, never fails the caller. Does nothing off unix.
pub fn Send(Row:&crate::Row::Struct) {

	#[cfg(unix)]
	{
		Send_Unix(Row);
	}

	#[cfg(not(unix))]
	{
		let _ = Row;
	}
}

/// Unix `Send`: connects lazily, writes the encoded line, and drops the
/// cached connection after a failed write.
#[cfg(unix)]
fn Send_Unix(Row:&crate::Row::Struct) {

	use std::{
		io::Write,
		os::unix::net::UnixStream,
		sync::{Mutex, OnceLock},
	};

	static Client:OnceLock<Mutex<Option<UnixStream>>> = OnceLock::new();

	let Ok(Socket) = std::env::var("WATER_EVENTS_SOCK") else {
		return;
	};

	let Socket = Socket.trim();

	if Socket.is_empty() {
		return;
	}

	let Line = Encode(std::process::id(), &Meta(), Row);

	let Ok(mut Guard) = Client.get_or_init(|| Mutex::new(None)).lock() else {
		return;
	};

	if Guard.is_none() {
		match UnixStream::connect(Socket) {
			Ok(Stream) => {
				let _ = Stream.set_nonblocking(true);

				*Guard = Some(Stream);
			},

			Err(_) => return,
		}
	}

	if let Some(Stream) = Guard.as_mut() {
		if Stream.write_all(Line.as_bytes()).is_err() {
			*Guard = None;
		}
	}
}
