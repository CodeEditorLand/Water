//! # Fabric::Legal: may a transport cross a wire?
//!
//! ## What this is
//!
//! An edge `u → v` is legal for a transport iff both endpoints list that
//! transport. Legality is per transport, so a wire may be legal for one
//! transport and illegal for another.
//!
//! ## What it refuses
//!
//! - An edge whose endpoints do not both speak the transport, or an endpoint
//!   that is not in the Fabric: `false`.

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
