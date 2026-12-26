//! # ResearchKeys::Keys::Render::Counts: Counts
//!
//! ## Contract
//!
//! - Leaf `Counts` of `ResearchKeys::Keys::Render`; the parent router contract
//!   applies.

/// Counts rows by one string field.
pub(in crate::Keys) fn Fn<F>(Rows:&[Row], Field:F) -> BTreeMap<String, usize>
where
	F: Fn(&Row) -> &str, {

	let mut Out:BTreeMap<String, usize> = BTreeMap::new();

	for Row in Rows {
		*Out.entry(Field(Row).to_owned()).or_insert(0) += 1;
	}

	Out
}

use std::collections::BTreeMap;

use crate::Row::Row;
