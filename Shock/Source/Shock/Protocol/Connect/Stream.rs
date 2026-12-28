//! # Shock::Protocol::Connect::Stream: open WebSocket stream type
//!
//! ## Contract
//!
//! - `Type`: the open WebSocket stream type used by every Shock step.
//!
//! ## Limits
//!
//! - Alias for `tokio_tungstenite::WebSocketStream<MaybeTlsStream<TcpStream>>`.

/// The open WebSocket stream type used by every Shock step.
pub type Type = tokio_tungstenite::WebSocketStream<
	tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,

>;
