//! # Shock::Failure: encode a per-target failure without aborting a batch
//!
//! ## What this is
//!
//! `Multi`, `MultiDrain` and `Switch::Multi` visit several targets in order;
//! one unreachable or broken target must not discard the outcomes of the
//! others. `Text` encodes a failure as `Error:<message>` (the free-form
//! outcome strings used by `Multi` / `Switch::Multi`); `JSON` encodes it as
//! `{"error":"<message>"}` so `MultiDrain` callers that parse JSON can skip
//! the failed target instead of refusing the whole batch.
//!
//! ## What it refuses
//!
//! - Nothing: plain string formatting.

/// Encodes a per-target failure as an outcome string.
pub fn Text(Error:&str) -> String { format!("Error:{}", Error) }

/// Encodes a per-target failure as a JSON object string.
pub fn JSON(Error:&str) -> String {
	serde_json::json!({ "error": Error }).to_string()
}
