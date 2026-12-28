//! # Emit::Gate::Require: refuse non-product surfaces
//!
//! ## Contract
//!
//! - `Fn(WaterDir, Surfaces) -> Result<Report::Struct, String>`: refuses any
//!   requested surface that is not `ProductTile` in the R2P2 ledger.
//! - Refuses `RouteState_Missing`, `RouteState_Invalid:<reason>` or `Emit
//!   refused: Non_Product_Surface: ...` when the ledger is absent, invalid or
//!   does not promote every requested surface to `ProductTile` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Empty requested surfaces are ignored; duplicates are counted once.

/// Refuses any requested surface that is not `ProductTile` in the R2P2 ledger.
///
/// # Errors
///
/// Returns `RouteState_Missing`, `RouteState_Invalid:<reason>` or
/// `Emit refused: Non_Product_Surface: ...` when the ledger is absent, invalid
/// or does not promote every requested surface to `ProductTile`.
pub fn Fn(
	WaterDir:&Path,

	Surfaces:&[String],
) -> Result<Report::Struct, String> {

	let (Product_Tiles, Ledger_Total) = super::Read_Ledger::Fn(WaterDir)?;

	let Requested:BBTreeSet<String> = Surfaces
		.iter()
		.filter(|Item| !Item.trim().is_empty())
		.cloned()
		.collect();

	let Refused:Vec<String> = Requested
		.iter()
		.filter(|Item| !Product_Tiles.contains(*Item))
		.cloned()
		.collect();

	let Product = Requested.len().saturating_sub(Refused.len());

	let Sample = Refused.iter().take(5).cloned().collect::<Vec<_>>();

	let Report = Report::Struct {
		Total:Requested.len(),

		Product,

		Refused:Refused.len(),

		Sample,

		Ledger_Total,

		Ledger_ProductTile:Product_Tiles.len(),
	};

	if Report.Refused > 0 {
		return Err(format!(
			"Emit refused: Non_Product_Surface: total={} product={} refused={} \
			 sample={}",
			Report.Total,

			Report.Product,

			Report.Refused,

			Report.Sample.join(",")
		));
	}

	Ok(Report)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use super::Report;
