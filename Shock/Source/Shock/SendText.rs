//! # Shock::SendText: a text frame
//!
//! ## What this is
//!
//! Sends one `tungstenite` `Message::Text`; the crate owns frame encoding and
//! masking.
//!
//! ## What it refuses
//!
//! - A socket write failure.

use futures_util::SinkExt;
use tokio_tungstenite::tungstenite::Message;

/// Writes one text frame.
pub async fn Fn(
	Stream:&mut crate::Shock::Connect::Stream,

	Text:&str,
) -> Result<(), String> {
	Stream
		.send(Message::Text(Text.into()))
		.await
		.map_err(|Error| Error.to_string())
}
