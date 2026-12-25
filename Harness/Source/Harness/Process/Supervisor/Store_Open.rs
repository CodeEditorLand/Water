//! # Harness::Harness::Process::Supervisor::Store_Open: Store Open
//!
//! ## Contract
//!
//! - Leaf `Store_Open` of `Harness::Harness::Process::Supervisor`; the parent
//!   router contract applies.

/// Opens the durable events ledger and returns its last mark.
///
/// # Errors
///
/// Returns `Events_Store_Failed: <error>` when the store cannot open, or
/// `Events_Store_Poisoned` when its lock is poisoned.
pub fn Fn(
	WaterDir:&Path,
) -> Result<
	(Arc<Mutex<::Events::Ledger::Durable::Store::Struct>>, Option<(u64, u64)>),
	String,
> {
	let StorePath = ::Events::Ledger::Durable::Path::Fn(WaterDir);

	let Store = Arc::new(Mutex::new(
		::Events::Ledger::Durable::Store::Struct::Open(&StorePath)
			.map_err(|Error| format!("Events_Store_Failed: {}", Error))?,
	));

	let Mark = {
		let Ledger =
			Store.lock().map_err(|_| "Events_Store_Poisoned".to_string())?;

		Ledger.Last()
	};

	Ok((Store, Mark))
}

use std::{
	path::Path,
	sync::{Arc, Mutex},
};
