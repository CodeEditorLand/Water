//! # LibraryWater::Repository::Write::Canonical: canonical tile JSON
//!
//! ## Contract
//!
//! - `Fn(Tile:&crate::Tile::Struct) -> String`: renders the tile through the
//!   private `Row` view with `serde_json` and appends `\n`; a serialization
//!   error falls back to an empty body (`unwrap_or_default`).
//!
//! ## Limits
//!
//! - Relies on `Row` field order for JSON key order and does not sort keys.

/// Renders a tile to canonical JSON text with a trailing newline.
pub fn Fn(Tile:&crate::Tile::Struct) -> String {

	format!(
		"{}\n",

		serde_json::to_string(&Row {
			ID:&Tile.ID,

			Route:&Tile.Route,

			Surface:&Tile.Surface,

			Provider:&Tile.Provider,

			Handler:&Tile.Handler,

			To:&Tile.To,

			Via:&Tile.Via,

			State:Tile.State.Str(),

			Parent:Tile.Parent.as_deref(),

			Depth:Tile.Depth,

			Flow:&Tile.Flow,

			Owner:&Tile.Owner,

			Digest:&Tile.Digest,
		})
		.unwrap_or_default()
	)
}

use super::Row::Struct as Row;
