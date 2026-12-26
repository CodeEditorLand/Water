//! # Parity::Parity::Expected_Flow: expected probe failure flow
//!
//! ## Contract
//!
//! - `Fn(Flow) -> bool`: true when `Flow` contains `/fail`; the explicit
//!   `fuzz/fail`, `ui/fail` and `synthetic/fail` alternatives are subsumed by
//!   it.
//!
//! ## Limits
//!
//! - A substring predicate; it does not parse the flow path or check that the
//!   flow exists.

/// Whether a `Flow` names an expected probe failure.
pub fn Fn(Flow:&str) -> bool {

	Flow.contains("fuzz/fail")

		|| Flow.contains("ui/fail")

		|| Flow.contains("synthetic/fail")

		|| Flow.contains("/fail")
}
