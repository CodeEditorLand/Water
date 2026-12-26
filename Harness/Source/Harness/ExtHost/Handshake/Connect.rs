//! # Harness::Harness::ExtHost::Handshake::Connect: Connect
//!
//! ## Contract
//!
//! - Leaf `Connect` of `Harness::Harness::ExtHost::Handshake`; the parent
//!   router contract applies.

/// Waits until the server accepts TCP connections on `ServerPort`.
pub(in crate::Harness::ExtHost) async fn Fn(
	ServerPort:u16,

	Process:&mut Guard,
) -> Result<TcpStream, String> {

	let Address = format!("127.0.0.1:{}", ServerPort);

	let Deadline = Instant::now() + ListenTimeout::Const;

	loop {
		if let Some(Status) = Process.Try_Wait()? {
			return Err(format!("Server_Exited: {}", Status));
		}

		match tokio::time::timeout(Poll::Const, TcpStream::connect(&Address))
			.await
		{
			Ok(Ok(Stream)) => return Ok(Stream),

			_ => {},
		}

		if Instant::now() >= Deadline {
			return Err("Server_Listen_Timeout".into());
		}

		tokio::time::sleep(Poll::Const).await;
	}
}

use std::time::Instant;

use tokio::net::TcpStream;

use crate::Harness::Child::Guard::Struct as Guard;

use super::Contract::{ListenTimeout, Poll};
