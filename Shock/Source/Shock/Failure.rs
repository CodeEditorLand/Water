//! # Shock::Failure: encode a per-target failure without aborting a batch
//!
//! ## Contract
//!
//! - `Text(<Error>) -> String`: encodes a failure as `Error:<message>` for the
//!   free-form outcome strings used by `Multi` and `Switch::Multi`.
//! - `JSON(<Error>) -> String`: encodes a failure as `{"error":"<message>"}` so
//!   `MultiDrain` callers that parse JSON can skip the failed target instead of
//!   refusing the whole batch.
//! - `MUST` keep one unreachable or broken target from discarding the outcomes
//!   of the others.
//!
//! ## Limits
//!
//! - Plain string formatting: no errors and no escaping beyond `serde_json`'s
//!   JSON encoding.

/// Encodes a per-target failure as an outcome string.
pub fn Text(Error:&str) -> String { format!("Error:{}", Error) }

/// Encodes a per-target failure as a JSON object string.
pub fn JSON(Error:&str) -> String {

	serde_json::json!({ "error": Error }).to_string()
}
