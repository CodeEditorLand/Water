//! # ResearchKeys::Test::Keys::Support::Crate_Root: Crate_Root

//! ## Contract
//!
//! - Leaf `Support::Crate_Root` of `ResearchKeys::Test::Keys`; the parent
//!   router contract applies.

/// The research crate root where the checked-in fixture lives.
pub fn Fn() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")) }

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use ResearchKeys::{Keys, Row::Row};
