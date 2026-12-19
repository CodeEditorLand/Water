//! # Events::Live: the best-effort socket line protocol
//!
//! ## What this is
//!
//! One newline-delimited JSON line per recorded row, written to the unix
//! socket named by `WATER_EVENTS_SOCK` when set. The line carries the process
//! id, the session metadata (`revision`, `parser`, `path`) and the row wire
//! object. `Send` is non-blocking and best-effort: a missing listener, a full
//! buffer or a broken pipe drops the connection and never fails the record
//! call. The supervisor side decodes lines with `Decode` and appends them to
//! its durable store.
//!
//! ## What it refuses
//!
//! - Nothing at the write side: every failure is swallowed by design.
//! - A malformed line at `Decode`: returned as `Err`.

/// Encodes one live line (with trailing newline).
pub fn Encode(
	PID:u32,

	Meta:&crate::Durable::Meta,

	Row:&crate::Row::Struct,
) -> String {
	let Value = serde_json::json!({
		"path": Meta.Path,
		"parser": Meta.Parser,
		"pid": PID,
		"revision": Meta.Revision,
		"row": Row.To_Value()
	});

	format!("{}\n", Value)
}

/// Decodes one live line into `(pid, meta, row)`.
pub fn Decode(Line:&str) -> Result<(u32, crate::Durable::Meta, crate::Row::Struct), String> {
	let Value:serde_json::Value =
		serde_json::from_str(Line).map_err(|Error| Error.to_string())?;

	let PID = Value
		.get("pid")
		.and_then(|Item| Item.as_u64())
		.ok_or_else(|| "Live_PID_Missing".to_string())? as u32;

	let Meta = crate::Durable::Meta::From_Value(&Value)?;

	let Row_Value = Value
		.get("row")
		.ok_or_else(|| "Live_Row_Missing".to_string())?;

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
/// best-effort, never fails the caller.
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
