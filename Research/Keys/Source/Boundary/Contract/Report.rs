//! # ResearchKeys::Boundary::Contract::Report: Report
//!
//! ## Contract
//!
//! - Leaf `Report` of `ResearchKeys::Boundary::Contract`; the parent router
//!   contract applies.

/// Result of a passing boundary scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Product crate roots that exist and were scanned.
	pub ProductCrates:Vec<String>,

	/// Product manifest files (`Cargo.toml`, `package.json`) scanned.
	pub Manifests:usize,

	/// Product source/generated/override files scanned.
	pub Sources:usize,

	/// Research fixture artifacts found under `Element/Water/Research/Keys`.
	pub ResearchArtifacts:Vec<String>,
}
