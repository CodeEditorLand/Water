//! # Events::Take: take every row out of the bbtree ring
//!
//! ## What this is
//!
//! Scans the map in key order into a `Vec`, then replaces the map with an
//! empty one and resets the count.
//!
//! ## What it refuses
//!
//! - A poisoned lock: `Store_Poisoned`.

use std::ops::ControlFlow;

use bbtree::BBTreeMap;

/// Takes all rows from the store in sequence order.
pub fn Fn() -> Result<Vec<crate::Row::Struct>, String> {
	let mut Guard =
		crate::Store::Fn().lock().map_err(|_| "Store_Poisoned".to_string())?;

	let mut Out:Vec<crate::Row::Struct> = Vec::new();

	Guard.Map.scan(.., |_, Row:&crate::Row::Struct| {
		Out.push(Row.clone());

		ControlFlow::<(), ()>::Continue(())
	});

	Guard.Map = BBTreeMap::new();

	Guard.Count = 0;

	Ok(Out)
}
