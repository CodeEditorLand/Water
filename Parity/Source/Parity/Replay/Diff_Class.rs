//! # Parity::Parity::Replay::Diff_Class: Diff Class
//!
//! ## Contract
//!
//! - Leaf `Diff_Class` of `Parity::Parity::Replay`; the parent router contract
//!   applies.

/// Classifies one replay mismatch by provider outcome.
pub fn Fn(Provider:&str, Replayed:&Result<String, String>) -> &'static str {

	match Provider {
		"Native" => {
			match Replayed {
				Err(Error) if Error == "Native_Miss" => "Native_Miss",

				Err(Error) if Error == "Native_Ambiguous" => "Native_Ambiguous",

				_ => "Native_Mismatch",
			}
		},

		"Discard" => "Provider_Discard",

		"Relay" => "Provider_Relay",

		_ => "Provider_Passthrough",
	}
}
