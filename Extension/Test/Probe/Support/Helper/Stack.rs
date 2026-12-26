//! # LibraryExtension::Test::Probe::Support::Helper::Stack: Stack

//! ## Contract
//!
//! - Leaf `Support::Helper::Stack` of `LibraryExtension::Test::Probe`; the
//!   parent router contract applies.

/// Stack strings of one event row.
pub fn Fn(Event:&Value) -> Vec<String> {

	Event
		.get("Stack")
		.and_then(Value::as_array)
		.map(|Items| {
			Items.iter().filter_map(Value::as_str).map(str::to_string).collect()
		})
		.unwrap_or_default()
}

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use LibraryExtension::Build;
