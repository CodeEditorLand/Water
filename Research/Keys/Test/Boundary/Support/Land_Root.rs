//! # ResearchKeys::Test::Boundary::Support::Land_Root: Land_Root

//! ## Contract
//!
//! - Leaf `Support::Land_Root` of `ResearchKeys::Test::Boundary`; the parent
//!   router contract applies.

/// The Land workspace root from this research crate.
pub fn Fn() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}

use std::path::PathBuf;

use ResearchKeys::Boundary;
