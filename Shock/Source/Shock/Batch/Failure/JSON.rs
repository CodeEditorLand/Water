//! # Shock::Batch::Failure::JSON: JSON failure encoding
//!
//! ## Contract
//!
//! - `Fn(Error:&str) -> String`: encodes a failure as `{"error":"<message>"}`
//!   so `MultiDrain` callers that parse JSON can skip the failed target instead
//!   of refusing the whole batch.
//!
//! ## Limits
//!
//! - Plain string formatting through `serde_json`'s JSON encoding.

/// Encodes a per-target failure as a JSON object string.
pub fn Fn(Error:&str) -> String {

	serde_json::json!({ "error": Error }).to_string()
}
