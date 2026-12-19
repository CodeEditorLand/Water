//! # Repository::Write: write a tile row (redb + projection)
//!
//! ## What this is
//!
//! Renders the tile to canonical JSON, applies `Repository::Merge` against the
//! `Tile` table of `<Root>/Water.redb`, and when changed inserts the row into
//! redb (authoritative) and writes the projection file
//! `tiles/<Route>/<slug>.json`.
//!
//! ## What it refuses
//!
//! - A conflicting row: refused by `Repository::Merge`.

use redb::{ReadableDatabase, ReadableTable};
use serde::Serialize;

#[derive(Serialize)]
struct Row<'a> {
	Id:&'a str,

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

/// Renders a tile to canonical JSON text.
pub fn Canonical(Tile:&crate::Tile::Struct) -> String {
	let Row = Row {
		Id:&Tile.ID,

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
	};

	format!("{}\n", serde_json::to_string(&Row).unwrap_or_default())
}

/// Writes a tile row, returning `Written`, `Unchanged` or a refusal.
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

	let Db = crate::Repository::Database::Fn(&Repository.Root)?;

	if !crate::Repository::Merge::Fn(
		({
			match Db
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
		let Write = Db.begin_write().map_err(|Error| Error.to_string())?;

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

	crate::File::Write(&File, &Text)?;

	Ok("Written".into())
}
