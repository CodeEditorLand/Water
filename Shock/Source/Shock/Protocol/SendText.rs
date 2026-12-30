//! # Shock::Protocol::SendText: a text frame
//!
//! ## Contract
//!
//! - `Fn(<Stream>, <Text>) -> Result<(), String>`: writes one `tungstenite`
//!   `Message::Text` carrying `<Text>` and awaits the sink send.
//! - Refuses a socket write failure (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `tungstenite` owns frame encoding and masking.

/// Writes one text frame.
///
/// # Errors
///
/// Returns the string form of a socket write failure.
pub async fn Fn(
	Stream:&mut crate::Shock::Connect::Stream::Type,

	Text:&str,
) -> Result<(), String> {

	Stream
		.send(Message::Text(Text.into()))
		.await
		.map_err(|Error| Error.to_string())
}

use futures_util::SinkExt;

use tokio_tungstenite::tungstenite::Message;
