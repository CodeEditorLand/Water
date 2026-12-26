//! # Events::Ring::Take: take every row out of the bbtree ring
//!
//! ## Contract
//!
//! - `Fn() -> Result<Vec<crate::Record::Row::Struct>, String>`: locks the
//!   store, scans the map in key order cloning every row into the result,
//!   replaces the map with an empty one and resets `Count` to `0`.
//! - `MUST` return rows in sequence order (mechanism: `BBTreeMap::iter` over
//!   the full key range).
//! - `MUST NOT` reset `Next`: sequences keep increasing after a take.
//! - Refuses a poisoned lock (`Store_Poisoned`) (mechanism: `Result`/`?`).
//!
//! ## Limits
//!
//! - Clones every row and holds the lock for the whole scan.
//! - Does not clear `Next`; a later `Push` continues from the last sequence.

/// Takes all rows from the store in sequence order.
///
/// # Errors
///
/// Returns `Store_Poisoned` when the mutex is poisoned.
pub fn Fn() -> Result<Vec<crate::Record::Row::Struct>, String> {

	let mut Guard = crate::Ring::Store::Fn()
		.lock()
		.map_err(|_| "Store_Poisoned".to_string())?;

	let mut Out:Vec<crate::Record::Row::Struct> = Vec::new();

	for (_, Row) in Guard.Map.iter() {
		Out.push(Row.clone());
	}

	Guard.Map = BBTreeMap::new();

	Guard.Count = 0;

	Ok(Out)
}

use bbtree::unsync::BBTreeMap;
