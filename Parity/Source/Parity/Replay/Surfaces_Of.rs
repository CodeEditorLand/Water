//! # Parity::Parity::Replay::Surfaces_Of: Surfaces Of
//!
//! ## Contract
//!
//! - Leaf `Surfaces_Of` of `Parity::Parity::Replay`; the parent router contract
//!   applies.

/// Reads the generated `Surfaces.rs` provider column and `NATIVE` handler
/// table, then overlays the authored `Override/Water/Surfaces.rs` provider
/// rows (override wins by `Surface`, mirroring Mountain's `Water_Override`
/// precedence). Missing trees yield empty maps.
///
/// # Errors
///
/// Returns a path-prefixed error when a present `Surfaces.rs` does not parse.
pub fn Fn(
	WaterDir:&Path,
) -> Result<
	(
		BBTreeMap<String, Row>,

		BBTreeMap<String, BBTreeMap<String, BBTreeSet<String>>>,
	),

	String,

> {

	let Root = WaterDir.join("Mountain").join("Configuration");

	let Generated = Root.join("Generated").join("Water").join("Surfaces.rs");

	let Override = Root.join("Override").join("Water").join("Surfaces.rs");

	let mut Providers:BBTreeMap<String, Row> = BBTreeMap::new();

	let mut Native:BBTreeMap<String, BBTreeMap<String, BBTreeSet<String>>> =
		BBTreeMap::new();

	if Generated.is_file() {
		Read_Surfaces::Fn(&Generated, &mut Providers, &mut Native)?;
	}

	// The authored override table wins by `Surface` at runtime under
	// `Water_Override`; replay the same precedence.
	if Override.is_file() {
		let mut Override_Providers:BBTreeMap<String, Row> = BBTreeMap::new();

		let mut Override_Native:BBTreeMap<
			String,

			BBTreeMap<String, BBTreeSet<String>>,

		> = BBTreeMap::new();

		Read_Surfaces::Fn(
			&Override,

			&mut Override_Providers,

			&mut Override_Native,
		)?;

		for (Surface, Row) in Override_Providers {
			Providers.insert(Surface, Row);
		}
	}

	Ok((Providers, Native))
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::{Contract::Row::Struct as Row, Read_Surfaces};
