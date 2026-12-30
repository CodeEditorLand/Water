//! # Harness::Harness::ExtHost::Session::Nonce: Nonce
//!
//! ## Contract
//!
//! - Leaf `Nonce` of `Harness::Harness::ExtHost::Session`; the parent router
//!   contract applies.

/// Builds the handshake auth nonce from the process id and wall clock.
pub(super) fn Fn() -> String {

	format!(
		"{:x}-{:x}",

		std::process::id(),

		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.unwrap_or_default()
			.as_nanos()
	)
}
