//! # Events::Take: take every row out of the ring
//!
//! ## What this is
//!
//! Locks the store and replaces it with an empty vector, returning the rows.
//!
//! ## What it refuses
//!
//! - A poisoned lock: `Store_Poisoned`.

/// Takes all rows from the store.
pub fn Fn() -> Result<Vec<crate::Row::Struct>, String> {
	let mut Guard = crate::Store::Fn().lock().map_err(|_| "Store_Poisoned".to_string())?;

	Ok(std::mem::take(&mut *Guard))
}
