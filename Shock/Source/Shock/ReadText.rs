//! # Shock::ReadText: read frames until a text frame
//!
//! ## What this is
//!
//! Reads `tungstenite` messages (the crate owns frame decoding, unmasking and
//! length parsing), answers pings with pongs, returns text frames, refuses
//! close frames.
//!
//! ## What it refuses
//!
//! - `Closed` on a close frame or exhausted stream, or a socket error.

use futures_util::StreamExt;
use tokio_tungstenite::tungstenite::Message;

/// Reads the next text frame payload.
pub async fn Fn(
	Stream:&mut crate::Shock::Connect::Stream,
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
