//! # ResearchKeys::Boundary::Contract::Skip: Skip
//!
//! ## Contract
//!
//! - Leaf `Skip` of `ResearchKeys::Boundary::Contract`; the parent router contract applies.

/// Directories skipped while scanning product crates.
pub(in crate::Keys::Boundary) const Const:&[&str] = &[
	"node_modules",
	"Target",
	"target",
	"Documentation",
	".git",
	"dist",
	"build",
	"coverage",
	".next",
];
