//! # ResearchKeys::Test::Keys::Support::Kinds: Kinds

//! ## Contract
//!
//! - Leaf `Support::Kinds` of `ResearchKeys::Test::Keys`; the parent router
//!   contract applies.

/// Counts rows by `Kind`.
pub fn Fn(Rows:&[Row]) -> BBTreeMap<String, usize> {

	let mut Out = BBTreeMap::new();

	for Row in Rows {
		*Out.entry(Row.Kind.clone()).or_insert(0) += 1;
	}

	Out
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use ResearchKeys::{Keys, Row::Row};
