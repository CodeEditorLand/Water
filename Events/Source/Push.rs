//! # Events::Push: append one row to the ring
//!
//! ## What this is
//!
//! Locks the store, pushes the row and drops the oldest rows beyond
//! `MaxEvents`.
//!
//! ## What it refuses
//!
//! - A poisoned lock: `Store_Poisoned`.

/// Appends one row to the store, bounded by `MaxEvents`.
pub fn Fn(Row:crate::Row::Struct) -> Result<(), String> {
	let mut Guard = crate::Store::Fn().lock().map_err(|_| "Store_Poisoned".to_string())?;

	Guard.push(Row);

	let Cap = crate::MaxEvents::Fn();

	if Guard.len() > Cap {
		let Drop = Guard.len() - Cap;
		Guard.drain(0..Drop);
	}

	Ok(())
}
