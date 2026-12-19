//! # WaterFlow::Flow::Digest::Files: digest input list
//!
//! ## What this is
//!
//! The ordered digest inputs; `policy.json` and `Harness/events.json` are
//! included only when present.
//!
//! ## What it refuses
//!
//! - Nothing: a static list.

pub const Entries:[&str; 5] = [
	"schema.json",
	"policy.json",
	"coverage.json",
	"reverse.json",
	"parity.json",
];
