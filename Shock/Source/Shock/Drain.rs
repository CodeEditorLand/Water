//! # Shock::Drain: read the in-memory events of a target
//!
//! ## What this is
//!
//! Evaluates `globalThis.__WaterNative.drain()` in the target: the addon
//! returns its event store as a JSON array string.
//!
//! ## What it refuses
//!
//! - Connect or evaluation failures.

/// Drains the in-memory events from `Target`, returns JSON.
pub async fn Fn(Target:&str) -> Result<String, String> {
	let mut Stream = crate::Shock::Connect::Fn(Target).await?;

	crate::Shock::Evaluate::Fn(&mut Stream, 1, Script::Drain::Text).await
}

#[cfg(test)]
mod Tests {
	#[test]
	fn Compiled_Script_Calls_Drain() {
		assert!(Script::Drain::Text.contains("__WaterNative"));

		assert!(Script::Drain::Text.contains("drain"));
	}
}
