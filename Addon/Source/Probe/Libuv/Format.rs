//! # Addon::Probe::Libuv::Format: format handle names
//!
//! ## Contract
//!
//! - `Fn(Handles:&[String]) -> String`: formats handle names as sorted
//!   `name=count` pairs joined by commas.
//!
//! ## Limits
//!
//! - Sorts by name; an empty list formats as the empty string.

/// Formats handle names as sorted `name=count` pairs joined by commas.
pub fn Fn(Handles:&[String]) -> String {

	let mut Counts:BBTreeMap<&str, usize> = BBTreeMap::new();

	for Name in Handles {
		*Counts.entry(Name.as_str()).or_insert(0) += 1;
	}

	Counts
		.into_iter()
		.map(|(Name, Count)| format!("{}={}", Name, Count))
		.collect::<Vec<String>>()
		.join(",")
}

use bbtree::unsync::BBTreeMap;
