//! # Shock::Protocol::SendPong: a pong frame
//!
//! ## Contract
//!
//! - `Fn(<Stream>, <Payload>) -> Result<(), String>`: writes one `tungstenite`
//!   `Message::Pong` carrying `<Payload>` and awaits the sink send.
//! - Refuses a socket write failure (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `tungstenite` owns frame encoding and masking.

/// Writes one pong frame.
///
/// # Errors
///
/// Returns the string form of a socket write failure.
pub async fn Fn(
	Stream:&mut crate::Shock::Connect::Stream::Type,

	Payload:&[u8],
) -> Result<(), String> {

	Stream
		.send(Message::Pong(Payload.to_vec().into()))
		.await
		.map_err(|Error| Error.to_string())
}

use futures_util::SinkExt;

use tokio_tungstenite::tungstenite::Message;
