//! # Shock::Drain: read the in-memory events of a target
//!
//! ## Contract
//!
//! - `Fn(<Target>) -> Result<String, String>`: connects to `Target` and
//!   evaluates `Script::Drain::Text`, which calls
//!   `globalThis.__WaterNative.drain()` and returns the addon's event store as
//!   a JSON array string.
//! - Refuses a connect or evaluation failure (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Returns the evaluated text verbatim; it does not parse or validate the
//!   JSON.
//! - Uses request id `1` for the single evaluation.

/// Drains the in-memory events from `Target`, returns JSON.
///
/// # Errors
///
/// Returns an `Err` when connecting to `Target` fails or the evaluation is
/// refused.
pub async fn Fn(Target:&str) -> Result<String, String> {
	let mut Stream = crate::Shock::Connect::Fn(Target).await?;

	crate::Shock::Evaluate::Fn(&mut Stream, 1, Script::Drain::Text).await
}

/// Checks that the compiled drain script targets the native probe store.
#[cfg(test)]
mod Tests {
	/// Asserts the compiled script names `__WaterNative` and `drain`.
	#[test]
	fn Compiled_Script_Calls_Drain() {
		assert!(Script::Drain::Text.contains("__WaterNative"));

		assert!(Script::Drain::Text.contains("drain"));
	}
}
