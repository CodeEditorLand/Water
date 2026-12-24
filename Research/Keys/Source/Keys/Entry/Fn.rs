//! # ResearchKeys::Keys::Entry::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `ResearchKeys::Keys::Entry`; the parent router contract applies.

use std::collections::BTreeSet;
use std::path::Path;

use crate::Keys::Ledger::{Dictionary, Map, Policy, Protocol, Schema};
use crate::Row::Row;

/// Derives the sorted research keys from the existing Water ledgers.
///
/// # Errors
///
/// Returns `Ledger_Missing` or `Ledger_Malformed` when any required ledger is
/// absent, unreadable, malformed or missing a required field.
pub fn Fn(WaterDir:&Path) -> Result<Vec<Row>, String> {
	let mut Rows:BTreeSet<Row> = BTreeSet::new();

	Protocol::Fn(WaterDir, &mut Rows)?;

	Schema::Fn(WaterDir, &mut Rows)?;

	Dictionary::Fn(WaterDir, &mut Rows)?;

	Policy::Fn(WaterDir, &mut Rows)?;

	Map::Fn(WaterDir, &mut Rows)?;

	Ok(Rows.into_iter().collect())
}
