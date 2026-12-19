//! # WaterParity::Parity::Expected_Flow: expected probe failure flow
//!
//! ## What this is
//!
//! Whether a recorded `Flow` names an expected probe failure: `fuzz/fail`,
//! `ui/fail`, `synthetic/fail`, or any flow containing `/fail`.
//!
//! ## What it refuses
//!
//! - Nothing: a pure predicate.

/// Whether a `Flow` names an expected probe failure.
pub fn Fn(Flow:&str) -> bool {
	Flow.contains("fuzz/fail")
		|| Flow.contains("ui/fail")
		|| Flow.contains("synthetic/fail")
		|| Flow.contains("/fail")
}
