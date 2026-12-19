//! # ExamplePassthrough::Pass: record then pass through
//!
//! ## What this is
//!
//! One call: measure, call the upstream, push an `Event` for the port, return
//! the upstream result unchanged (passthrough). The upstream can be a real
//! function or a mock - the recording is identical.
//!
//! ## What it refuses
//!
//! - Nothing: errors are the upstream's own.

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

	let DurationMS = Start.elapsed().as_millis() as u64;

	Events.push(Water::Event::Struct {
		Port:Port.into(),
		ArgsBytes:Value.len(),
		ResultBytes:Result.len(),
		DurationMS,
		Error:false,
		Flow:Flow.into(),
		Stack:Vec::new(),
	});

	Result
}
