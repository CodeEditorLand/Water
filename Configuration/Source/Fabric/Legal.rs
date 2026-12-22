//! # Fabric::Legal: may a transport cross a wire?
//!
//! ## Contract
//!
//! - `Fn(Fabric:&crate::Fabric::Struct, From:&str, To:&str, Transport:&str) ->
//!   bool`: returns true iff both `From` and `To` are ports in `Fabric` and
//!   both list `Transport` in `Transports`.
//! - Refuses a missing endpoint or a transport not listed by both endpoints
//!   with `false` (mechanism: `bool` early return).
//!
//! ## Limits
//!
//! - Does not require a `Wire` between the endpoints or check atoms, direction,
//!   or weave membership.

/// Returns whether `Transport` may cross `From → To`.
pub fn Fn(
	Fabric:&crate::Fabric::Struct,

	From:&str,

	To:&str,

	Transport:&str,
) -> bool {

	let Some(A) = Fabric.Find(From) else {
		return false;
	};

	let Some(B) = Fabric.Find(To) else {
		return false;
	};

	A.Transports.iter().any(|Item| Item == Transport)

		&& B.Transports.iter().any(|Item| Item == Transport)
}
