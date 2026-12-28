//! # ResearchKeys::Test::Keys::Support::Target: Target

//! ## Contract
//!
//! - Leaf `Support::Target` of `ResearchKeys::Test::Keys`; the parent router
//!   contract applies.

/// The Water `Target` directory holding the existing ledgers.
pub fn Fn() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join("Target")
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use ResearchKeys::{Keys, Row::Row};
