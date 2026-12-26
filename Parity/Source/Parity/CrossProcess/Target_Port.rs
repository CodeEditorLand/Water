//! # Parity::Parity::CrossProcess::Target_Port: target URL TCP port
//!
//! ## Contract
//!
//! - `Fn(Target:&str) -> Option<u64>`: extracts the TCP port from a
//!   `ws://host:port/path` target URL.
//!
//! ## Limits
//!
//! - Returns `None` for a URL without a scheme, authority or numeric port.

/// Extracts the TCP port from a `ws://host:port/path` target URL.
pub(super) fn Fn(Target:&str) -> Option<u64> {

	let Rest = Target
		.strip_prefix("ws://")
		.or_else(|| Target.strip_prefix("wss://"))
		.or_else(|| Target.strip_prefix("http://"))
		.or_else(|| Target.strip_prefix("https://"))?;

	let Authority = Rest.split('/').next().unwrap_or(Rest);

	let (_, Port) = Authority.rsplit_once(':')?;

	Port.parse::<u64>().ok()
}
