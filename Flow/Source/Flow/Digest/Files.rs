//! # Flow::Flow::Digest::Files: digest input list
//!
//! ## Contract
//!
//! - `Entries:[&str; 5]`: the ordered digest inputs, `schema.json`,
//!   `policy.json`, `coverage.json`, `reverse.json` and `parity.json`; callers
//!   skip a name whose file is absent.
//! - `MUST` stay the single list read by `Digest_Fn` and `File_Digests`
//!   (mechanism: both iterate `Entries`).
//!
//! ## Limits
//!
//! - Does not list `Harness/events.json`, so live harness events are not part
//!   of the fixpoint digest.
//! - Does not check that a listed file exists or is a file.

/// The ordered digest inputs; absent files are skipped by the callers.
pub const Entries:[&str; 5] = [
	"schema.json",
	"policy.json",
	"coverage.json",
	"reverse.json",
	"parity.json",
];
