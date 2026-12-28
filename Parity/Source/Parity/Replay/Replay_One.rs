//! # Parity::Parity::Replay::Replay_One: Replay One
//!
//! ## Contract
//!
//! - Leaf `Replay_One` of `Parity::Parity::Replay`; the parent router contract
//!   applies.

/// Replays one call through the provider's contract handler.
pub fn Fn(
	Provider:&str,

	Surface:&str,

	Args:&str,

	Index:&BBTreeMap<(String, String), BBTreeSet<String>>,

	Native:&BBTreeMap<String, BBTreeMap<String, BBTreeSet<String>>>,
) -> Result<String, String> {

	match Provider {
		"Native" => {
			if let Some(Entries) = Native.get(Surface) {
				let Some(Results) = Entries.get(Args) else {
					return Err("Native_Miss".to_string());
				};

				if Results.len() != 1 {
					return Err("Native_Ambiguous".to_string());
				}

				return Ok(Results.iter().next().cloned().unwrap_or_default());
			}

			let Some(Results) =
				Index.get(&(Surface.to_string(), Args.to_string()))

			else {
				return Err("Native_Miss".to_string());
			};

			if Results.len() != 1 {
				return Err("Native_Ambiguous".to_string());
			}

			Ok(Results.iter().next().cloned().unwrap_or_default())
		},

		"Discard" => Ok(String::new()),

		"Relay" => Err(format!("Relay:{Surface}")),

		_ => Err(format!("Passthrough:{Surface}")),
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
