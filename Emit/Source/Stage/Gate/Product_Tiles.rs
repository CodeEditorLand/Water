//! # Emit::Gate::Product_Tiles: product tile surface set
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<BBTreeSet<String>, String>`: returns the sorted
//!   `ProductTile` surface set from the R2P2 ledger.
//! - Refuses `RouteState_Missing` or `RouteState_Invalid:<reason>` when the
//!   ledger is absent or malformed (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Delegates validation to `Read_Ledger::Fn`.

/// Returns the sorted `ProductTile` surface set from the R2P2 ledger.
///
/// # Errors
///
/// Returns `RouteState_Missing` or `RouteState_Invalid:<reason>` when the
/// ledger is absent or malformed.
pub fn Fn(WaterDir:&Path) -> Result<BBTreeSet<String>, String> {

	let (Tiles, _) = super::Read_Ledger::Fn(WaterDir)?;

	Ok(Tiles)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
