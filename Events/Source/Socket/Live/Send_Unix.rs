//! # Events::Socket::Live::Send_Unix: unix live socket writer
//!
//! ## Contract
//!
//! - `Fn(Row:&Row::Struct)`: connects lazily, writes the encoded line, and
//!   drops the cached connection after a failed write.
//!
//! ## Limits
//!
//! - Non-blocking best effort; every failure is silently dropped.

/// Unix `Send`: connects lazily, writes the encoded line, and drops the
/// cached connection after a failed write.
#[cfg(unix)]
pub(super) fn Fn(Row:&crate::Record::Row::Struct) {

	static Client:OnceLock<Mutex<Option<UnixStream>>> = OnceLock::new();

	let Ok(Socket) = std::env::var("WATER_EVENTS_SOCK") else {
		return;
	};

	let Socket = Socket.trim();

	if Socket.is_empty() {
		return;
	}

	let Line = super::Encode::Fn(std::process::id(), &super::Meta::Fn(), Row);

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

	use std::{
		io::Write,
		os::unix::net::UnixStream,
		sync::{Mutex, OnceLock},
	};

	if let Some(Stream) = Guard.as_mut() {
		if Stream.write_all(Line.as_bytes()).is_err() {
			*Guard = None;
		}
	}
}
