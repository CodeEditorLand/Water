//! # Shock::SendPong: a pong frame
//!
//! ## What this is
//!
//! Sends one `tungstenite` `Message::Pong` with the ping payload.
//!
//! ## What it refuses
//!
//! - A socket write failure.

use futures_util::SinkExt;
use tokio_tungstenite::tungstenite::Message;

/// Writes one pong frame.
pub async fn Fn(
	Stream:&mut crate::Shock::Connect::Stream,

	Payload:&[u8],
) -> Result<(), String> {
	Stream
		.send(Message::Pong(Payload.to_vec().into()))
		.await
		.map_err(|Error| Error.to_string())
}
