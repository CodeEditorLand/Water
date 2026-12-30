//! # Parity::Parity::Differential::Classify::Tile_Chain: Tile Chain
//!
//! ## Contract
//!
//! - Leaf `Tile_Chain` of `Parity::Parity::Differential::Classify`; the parent
//!   router contract applies.

/// Generated tile chain text for one surface row.
pub(in crate::Parity::Comparison::Differential) fn Fn(
	Surface:&str,

	Row:Option<&Row>,
) -> String {

	match Row {
		Some(Item) => format!("{}>{}>{}", Surface, Item.Provider, Item.Tile),

		None => format!("Unknown>{}", Surface),
	}
}

use crate::Parity::Replay::Contract::Row::Struct as Row;
