//! # Events::Ring::Push: append one row to the bbtree ring
//!
//! ## Contract
//!
//! - `Fn(Row:crate::Record::Row::Struct) -> Result<(), String>`: locks the
//!   process store, inserts the row at `Next`, advances `Next`, increments
//!   `Count`, then drops the lowest keys while `Count` exceeds
//!   `MaxEvents::Fn()`.
//! - `MUST` keep the map ordered by sequence so eviction removes the oldest
//!   rows (mechanism: `BBTreeMap::scan` breaking on the first key).
//! - Refuses a poisoned lock (`Store_Poisoned`) and a failed insert
//!   (`Store_Insert_Failed`) (mechanism: `Result`/`?`).
//!
//! ## Limits
//!
//! - Does not report which rows were evicted.
//! - A failed insert leaves `Next` advanced by one and `Count` unchanged.
//! - Reads `MaxEvents::Fn()` on every call, so an environment change applies to
//!   the next push.

use std::ops::ControlFlow;

/// Appends one row to the store, bounded by `MaxEvents`.
///
/// # Errors
///
/// Returns `Store_Poisoned` when the mutex is poisoned and
/// `Store_Insert_Failed` when the map rejects the insert.
pub fn Fn(Row:crate::Record::Row::Struct) -> Result<(), String> {
	let mut Guard = crate::Ring::Store::Fn()
		.lock()
		.map_err(|_| "Store_Poisoned".to_string())?;

	let Seq = Guard.Next;

	Guard.Next += 1;

	Guard
		.Map
		.insert(Seq, Row)
		.map_err(|_| "Store_Insert_Failed".to_string())?;

	Guard.Count += 1;

	let Cap = crate::Ring::MaxEvents::Fn();

	while Guard.Count > Cap {
		let Some(Key) =
			Guard.Map.scan(.., |Key:&u64, _| ControlFlow::Break(*Key))
		else {
			break;
		};

		Guard.Map.remove(&Key);

		Guard.Count -= 1;
	}

	Ok(())
}
