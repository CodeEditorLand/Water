//! # LibraryWater::Repository::Write: write a tile row (redb + projection)
//!
//! ## Contract
//!
//! - `Canonical(Tile:&crate::Tile::Struct) -> String`: renders the tile through
//!   the private `Row` view with `serde_json` and appends `\n`; a serialization
//!   error falls back to an empty body (`unwrap_or_default`).
//! - `Fn(Repository:&crate::Repository::Struct, Tile:&crate::Tile::Struct) ->
//!   Result<String, String>`: chooses the clone path when `Depth > 0 &&
//!   Parent.is_some()` and the base path otherwise, reads the current `Tile`
//!   table value at `Tile.ID` (missing table treated as `None`), applies
//!   `Repository::Merge`, returns `Ok("Unchanged")` on a digest match,
//!   otherwise inserts the row into redb in one write transaction, commits,
//!   writes the projection file via `File::Write`, and returns `Ok("Written")`.
//! - Refuses a conflicting row with `Digest_Conflict` propagated from
//!   `Repository::Merge` (mechanism: `Result`/`?`).
//! - Refuses database, table, or file errors with their error strings
//!   (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Does not make the redb commit and projection file write atomic: a file
//!   write failure after commit leaves the store and projection divergent.
//! - Writes only the `Tile` table, not `Receipt`, and does not validate tile
//!   fields or verify `Tile.Digest`.
//! - `Canonical` relies on `Row` field order for JSON key order and does not
//!   sort keys.

use redb::{ReadableDatabase, ReadableTable};

use serde::Serialize;

/// Serialization view of a `Tile` row; field order defines JSON key order.
#[derive(Serialize)]
struct Row<'a> {

	ID:&'a str,

	Route:&'a str,

	Surface:&'a str,

	Provider:&'a str,

	Handler:&'a str,

	To:&'a str,

	Via:&'a str,

	State:&'a str,

	Parent:Option<&'a str>,

	Depth:u16,

	Flow:&'a str,

	Owner:&'a str,

	Digest:&'a str,
}

/// Renders a tile to canonical JSON text with a trailing newline.
pub fn Canonical(Tile:&crate::Tile::Struct) -> String {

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

/// Writes a tile row, returning `Written`, `Unchanged` or a refusal.
///
/// # Errors
///
/// Returns `Digest_Conflict` when the stored row has a different digest, or
/// the underlying database, table, or file error string.
pub fn Fn(
	Repository:&crate::Repository::Struct,

	Tile:&crate::Tile::Struct,
) -> Result<String, String> {

	let File = if Tile.Depth > 0 && Tile.Parent.is_some() {
		crate::Repository::Path::Clone(
			&Repository.Root,

			&Tile.Route,

			&Tile.Surface,

			Tile.Depth,
		)
	} else {
		crate::Repository::Path::Fn(
			&Repository.Root,

			&Tile.Route,

			&Tile.Surface,
		)
	};

	let Text = Canonical(Tile);

	let DB = crate::Repository::Database::Fn(&Repository.Root)?;

	if !crate::Repository::Merge::Fn(
		({
			match DB
				.begin_read()
				.map_err(|Error| Error.to_string())?
				.open_table(crate::Repository::Table::Tile)

			{
				Ok(Table) => {
					Table
						.get(Tile.ID.as_str())
						.map_err(|Error| Error.to_string())?
						.map(|Item| Item.value().to_string())
				},

				Err(redb::TableError::TableDoesNotExist(_)) => None,

				Err(Error) => return Err(Error.to_string()),
			}
		})
		.as_deref(),

		&Text,
	)? {
		return Ok("Unchanged".into());
	}

	{
		let Write = DB.begin_write().map_err(|Error| Error.to_string())?;

		{
			let mut Table = Write
				.open_table(crate::Repository::Table::Tile)
				.map_err(|Error| Error.to_string())?;

			Table
				.insert(Tile.ID.as_str(), Text.as_str())
				.map_err(|Error| Error.to_string())?;
		}

		Write.commit().map_err(|Error| Error.to_string())?;
	}

	Hosted::File::Write::Fn(&File, &Text)?;

	Ok("Written".into())
}
