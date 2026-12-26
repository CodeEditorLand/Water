//! # Shock::Protocol::Connect: target to an open WebSocket stream
//!
//! ## Contract
//!
//! - `Fn(<Target>) -> Result<Stream, String>`: resolves the target with
//!   `Resolve::Fn`, validates the URL with `Parse::Fn`, and connects with
//!   `tokio_tungstenite::connect_async` under the 10-second `Timeout`.
//! - `MUST` bound the handshake by `Timeout` so a stalled socket cannot hang a
//!   batch.
//! - Refuses a resolve or parse failure, a handshake failure
//!   (`connect:<error>`), or an elapsed timeout (`Timeout`) (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - TCP connect, HTTP upgrade and WebSocket framing are owned by
//!   `tokio-tungstenite`; the returned `Stream` is that crate's type.
//! - The HTTP response is discarded; only the open stream is returned.

pub mod Stream;

mod Timeout;

/// Connects to `Target` and completes the WebSocket handshake.
///
/// # Errors
///
/// Returns an `Err` when the target cannot be resolved or parsed, the
/// handshake fails (`connect:<error>`), or the timeout elapses (`Timeout`).
pub async fn Fn(Target:&str) -> Result<Stream::Type, String> {

	let URL = crate::Shock::Resolve::Fn(Target).await?;

	let _ = crate::Shock::Parse::Fn(&URL)?;

	let (Stream, _) = tokio::time::timeout(
		Timeout::Const,

		tokio_tungstenite::connect_async(URL.as_str()),
	)
	.await
	.map_err(|_| "Timeout".to_string())?
	.map_err(|Error| format!("connect:{}", Error))?;

	Ok(Stream)
}
