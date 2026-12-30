//! # Harness::Harness::Process::Server::Tree::Reusable: Reusable
//!
//! ## Contract
//!
//! - Leaf `Reusable` of `Harness::Harness::Process::Server::Tree`; the parent
//!   router contract applies.

/// True when the built server tree can be reused (`WATER_REBUILD=1` forces a
/// rebuild).
pub fn Fn(RestRoot:&Path) -> bool {

	if std::env::var("WATER_REBUILD").map(|Value| Value == "1").unwrap_or(false)

	{
		return false;
	}

	Reusable_Tree::Fn(&Hosted::File::Canonical::Fn(&Target::Fn(RestRoot)))
}

use std::path::Path;

use super::{Reusable_Tree, Target};
