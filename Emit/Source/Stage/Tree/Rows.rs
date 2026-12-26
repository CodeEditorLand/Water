//! # Emit::Tree::Rows: declared tree contracts
//!
//! ## Contract
//!
//! - `Fn() -> &'static [Contract::Struct]`: the declared per-Element tree
//!   contracts, sorted by `Element`.
//!
//! ## Limits
//!
//! - A fixed literal table; it does not read `Cargo.toml`.

/// The declared per-Element tree contracts, sorted by `Element`.
pub fn Fn() -> &'static [Contract::Struct] {

	&[
		Contract::Struct {
			Element:"Cocoon",

			Owner:"Water Emit",

			Generated:Common::Surface::Path::Roots::GeneratedRoot::Const,

			Override:"",

			Features:"Water_Generated",
		},

		Contract::Struct {
			Element:"Mountain",

			Owner:"Water Emit",

			Generated:Common::Surface::Path::Roots::WaterGeneratedRoot::Const,

			Override:Common::Surface::Path::Roots::WaterOverrideRoot::Const,

			Features:"Water_Generated, Water_Override",
		},

		Contract::Struct {
			Element:"Vine",

			Owner:"Water Emit",

			Generated:Common::Surface::Path::Roots::GeneratedRoot::Const,

			Override:"",

			Features:"Water_Generated",
		},
	]
}

use super::Contract;
