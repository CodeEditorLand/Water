//! # Reverse::Reverse::Artifact::Artifacts_Of: Artifacts Of
//!
//! ## Contract
//!
//! - Leaf `Artifacts_Of` of `Reverse::Reverse::Artifact`; the parent router
//!   contract applies.

/// Sorted reverse artifact paths relative to `WaterDir`: one stub per declared
/// surface plus `Module.rs` and `Matrix.rs`.
pub fn Fn(Artifacts:&BBTreeSet<String>) -> Vec<String> {

	let Base = crate::Reverse::Contract::Generated::Const;

	let mut Paths:Vec<String> = Artifacts
		.iter()
		.map(|Surface| format!("{Base}/{Surface}.rs"))
		.collect();

	Paths.push(format!("{Base}/Module.rs"));

	Paths.push(format!("{Base}/Matrix.rs"));

	Paths.sort();

	Paths
}

use bbtree::unsync::BBTreeSet;
