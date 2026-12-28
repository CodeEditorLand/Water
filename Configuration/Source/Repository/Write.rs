//! # LibraryWater::Repository::Write: write a tile row (redb + projection)
//!
//! ## Contract
//!
//! - `Canonical::Fn(Tile:&crate::Tile::Struct) -> String`: renders the tile
//!   through the private `Row` view with `serde_json` and appends `\n`; a
//!   serialization error falls back to an empty body (`unwrap_or_default`).
//! - `Fn(Repository:&crate::Repository::Handle::Struct,
//!   Tile:&crate::Tile::Struct) -> Result<String, String>`: chooses the clone
//!   path when `Depth > 0 && Parent.is_some()` and the base path otherwise,
//!   reads the current `Tile` table value at `Tile.ID` (missing table treated
//!   as `None`), applies `Repository::Merge`, returns `Ok("Unchanged")` on a
//!   digest match, otherwise inserts the row into redb in one write
//!   transaction, commits, writes the projection file via `File::Write`, and
//!   returns `Ok("Written")`.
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
//! - `Canonical::Fn` relies on `Row` field order for JSON key order and does
//!   not sort keys.

/// Canonical tile JSON rendering.
#[path = "Write/Canonical.rs"]
pub mod Canonical;

#[path = "Write/Row.rs"]
mod Row;

/// Writes a tile row, returning `Written`, `Unchanged` or a refusal.
///
/// # Errors
///
/// Returns `Digest_Conflict` when the stored row has a different digest, or
/// the underlying database, table, or file error string.
pub fn Fn(
	Repository:&crate::Repository::Handle::Struct,

	Tile:&crate::Tile::Struct,
) -> Result<String, String> {

	let File = if Tile.Depth > 0 && Tile.Parent.is_some() {
		crate::Repository::Path::Clone::Fn(
			&Repository.Root,

			&Tile.Route,

			&Tile.Surface,

			Tile.Depth,
		)
	} else {
		crate::Repository::Path::Fn::Fn(
			&Repository.Root,

			&Tile.Route,

			&Tile.Surface,
		)
	};

	let Text = Canonical::Fn(Tile);

	let DB = crate::Repository::Database::Fn(&Repository.Root)?;

	if !crate::Repository::Merge::Fn(
		({
			match DB
				.begin_read()
				.map_err(|Error| Error.to_string())?
				.open_table(crate::Repository::Table::Tile::Const)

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
				.open_table(crate::Repository::Table::Tile::Const)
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

use redb::{ReadableDatabase, ReadableTable};
