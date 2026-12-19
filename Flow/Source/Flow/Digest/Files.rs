//! # Flow::Flow::Digest::Files: digest input list
//!
//! ## Contract
//!
//! - `Entries:[&str; 6]`: the ordered digest inputs, `schema.json`,
//!   `policy.json`, `coverage.json`, `reverse.json`, `parity.json` and
//!   `Harness/events.json`; callers skip a name whose file is absent.
//! - `MUST` stay the single list read by `Digest_Fn` and `File_Digests`
//!   (mechanism: both iterate `Entries`).
//!
//! ## Limits
//!
//! - Does not check that a listed file exists or is a file.

/// The ordered digest inputs; absent files are skipped by the callers.
pub const Entries:[&str; 6] = [
	"schema.json",
	"policy.json",
	"coverage.json",
	"reverse.json",
	"parity.json",
	"Harness/events.json",
];
