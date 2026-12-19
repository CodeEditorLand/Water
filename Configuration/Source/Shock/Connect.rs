//! # Shock::Connect: target to an open WebSocket stream
//!
//! ## What this is
//!
//! `Resolve` → `Parse` → `tokio-tungstenite::connect_async`: the crate owns the
//! TCP connect, the HTTP upgrade handshake and the WebSocket framing.
//!
//! ## What it refuses
//!
//! - Connection, resolve, parse or handshake failures.

/// The open WebSocket stream type used by every Shock step.
pub type Stream = tokio_tungstenite::WebSocketStream<
	tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
>;

/// Connects to `Target` and completes the WebSocket handshake.
pub async fn Fn(Target:&str) -> Result<Stream, String> {
	let URL = crate::Shock::Resolve::Fn(Target).await?;

	let _ = crate::Shock::Parse::Fn(&URL)?;

	let (Stream, _) = tokio_tungstenite::connect_async(URL.as_str())
		.await
		.map_err(|Error| format!("connect:{}", Error))?;

	Ok(Stream)
}
