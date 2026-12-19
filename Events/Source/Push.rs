//! # Events::Push: append one row to the bbtree ring
//!
//! ## What this is
//!
//! Locks the store, inserts the row at the next sequence and drops the oldest
//! rows (lowest keys) beyond `MaxEvents`.
//!
//! ## What it refuses
//!
//! - A poisoned lock: `Store_Poisoned`.

use std::ops::ControlFlow;

/// Appends one row to the store, bounded by `MaxEvents`.
pub fn Fn(Row:crate::Row::Struct) -> Result<(), String> {
	let mut Guard =
		crate::Store::Fn().lock().map_err(|_| "Store_Poisoned".to_string())?;

	let Seq = Guard.Next;

	Guard.Next += 1;

	Guard
		.Map
		.insert(Seq, Row)
		.map_err(|_| "Store_Insert_Failed".to_string())?;

	Guard.Count += 1;

	let Cap = crate::MaxEvents::Fn();

	while Guard.Count > Cap {
		let Oldest = Guard.Map.scan(.., |Key:&u64, _| ControlFlow::Break(*Key));

		let Some(Key) = Oldest else {
			break;
		};

		Guard.Map.remove(&Key);

		Guard.Count -= 1;
	}

	Ok(())
}
