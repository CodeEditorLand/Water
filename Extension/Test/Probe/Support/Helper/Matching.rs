//! # LibraryExtension::Test::Probe::Support::Helper::Matching: Matching

//! ## Contract
//!
//! - Leaf `Support::Helper::Matching` of `LibraryExtension::Test::Probe`; the
//!   parent router contract applies.

/// Events whose `Port` and `Flow` match, optionally restricted to one `PID`.
pub fn Fn<'A>(
	Events:&'A [Value],

	Port:&str,

	Flow:&str,

	Pid:Option<u64>,
) -> Vec<&'A Value> {

	Events
		.iter()
		.filter(|Each| {
			Each.get("Port").and_then(Value::as_str) == Some(Port)

				&& Each.get("Flow").and_then(Value::as_str) == Some(Flow)

				&& Pid.is_none_or(|Wanted| {
					Each.get("PID").and_then(Value::as_u64) == Some(Wanted)
				})
		})
		.collect()
}

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use LibraryExtension::Build;
