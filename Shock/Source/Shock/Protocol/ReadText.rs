//! # Shock::Protocol::ReadText: read frames until a text frame
//!
//! ## Contract
//!
//! - `Fn(<Stream>) -> Result<String, String>`: reads `tungstenite` messages
//!   until a text frame; answers each ping with a pong via `SendPong::Fn`,
//!   skips other non-text frames, and returns the text payload.
//! - `MUST` keep reading across pings and non-text frames instead of returning
//!   them.
//! - Refuses a close frame or exhausted stream (`Closed`) and a socket or
//!   pong-write error (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `tungstenite` owns frame decoding, unmasking and length parsing.
//! - Binary and pong frames are skipped without surfacing their payload.

/// Reads the next text frame payload.
///
/// # Errors
///
/// Returns `Closed` on a close frame or an exhausted stream, or the string
/// form of a socket or pong-write error.
pub async fn Fn(
	Stream:&mut crate::Shock::Connect::Stream::Type,
) -> Result<String, String> {

	loop {
		match Stream.next().await {
			None => return Err("Closed".into()),

			Some(Err(Error)) => return Err(Error.to_string()),

			Some(Ok(Message::Text(Text))) => return Ok(Text.to_string()),

			Some(Ok(Message::Close(_))) => return Err("Closed".into()),

			Some(Ok(Message::Ping(Payload))) => {
				crate::Shock::SendPong::Fn(Stream, &Payload).await?;

				continue;
			},

			Some(Ok(_)) => continue,
		}
	}
}

use futures_util::StreamExt;

use tokio_tungstenite::tungstenite::Message;
