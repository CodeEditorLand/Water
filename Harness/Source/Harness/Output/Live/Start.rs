//! # Harness::Harness::Output::Live::Start: Start
//!
//! ## Contract
//!
//! - Leaf `Start` of `Harness::Harness::Output::Live`; the parent router
//!   contract applies.

/// Starts the live socket reader feeding `Store`.
///
/// # Errors
///
/// Returns `Events_Live_Bind_Failed: <message>` when the socket directory or
/// socket cannot be created on Unix; on non-Unix it always returns
/// `Guard::Struct::Empty()`.
pub fn Fn(
	WaterDir:&Path,

	Store:Arc<Mutex<::Events::Ledger::Durable::Store::Struct>>,
) -> Result<Guard, String> {
	#[cfg(not(unix))]
	{
		let _ = (WaterDir, Store);

		Ok(Guard::Empty())
	}

	#[cfg(unix)]
	{
		super::Start_Unix::Fn(WaterDir, Store)
	}
}

use std::{
	path::Path,
	sync::{Arc, Mutex},
};

use super::Guard::Struct as Guard;
