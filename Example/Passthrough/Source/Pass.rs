//! # LibraryExamplePassthrough::Pass: record then pass through
//!
//! ## Contract
//!
//! - `Fn(Port:&str, Value:&str, Upstream:&dyn Fn(&str) -> String, Events:&mut
//!   Vec<Water::Event::Struct>, Flow:&str) -> String`: measures the call,
//!   invokes `Upstream(Value)`, pushes one event with `ArgsBytes` =
//!   `Value.len()`, `ResultBytes` = result length, elapsed `DurationMS`,
//!   `Error: false`, the given `Flow` and an empty `Stack`, and returns the
//!   upstream result unchanged.
//! - `MUST NOT` alter the upstream result: a real and a mock upstream are
//!   recorded identically (mechanism: the result is returned as produced).
//! - Refuses nothing: no `Result`; an upstream panic propagates (mechanism:
//!   direct call).
//!
//! ## Limits
//!
//! - Records `Error: false` unconditionally and never records the call stack.
//! - `DurationMS` is truncated by `as_millis() as u64`; sizes are `len()`
//!   bytes.

/// Records one call and passes the value through `Upstream`.
pub fn Fn(
	Port:&str,

	Value:&str,

	Upstream:&dyn Fn(&str) -> String,

	Events:&mut Vec<Water::Event::Struct>,

	Flow:&str,
) -> String {

	let Start = std::time::Instant::now();

	let Result = Upstream(Value);

	Events.push(Water::Event::Struct {
		ArgsBytes:Value.len(),
		DurationMS:Start.elapsed().as_millis() as u64,
		Error:false,
		Flow:Flow.into(),
		Port:Port.into(),
		ResultBytes:Result.len(),
		Stack:Vec::new(),
	});

	Result
}
