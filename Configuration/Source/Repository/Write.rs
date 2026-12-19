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

/// Renders a tile to canonical JSON text.
pub fn Canonical(Tile:&crate::Tile::Struct) -> String {
	format!(
		"{{\"Id\":\"{}\",\"Route\":\"{}\",\"Surface\":\"{}\",\"Provider\":\"\
		 {}\",\"Handler\":\"{}\",\"To\":\"{}\",\"Via\":\"{}\",\"State\":\"{}\"\
		 ,\"Parent\":{},\"Depth\":{},\"Flow\":\"{}\",\"Owner\":\"{}\",\"\
		 Digest\":\"{}\"}}\n",
		Tile.ID,
		Tile.Route,
		Tile.Surface,
		Tile.Provider,
		Tile.Handler,
		Tile.To,
		Tile.Via,
		Tile.State.Str(),
		(match &Tile.Parent {
			Some(Item) => format!("\"{}\"", Item),

			None => "null".into(),
		}),
		Tile.Depth,
		Tile.Flow,
		Tile.Owner,
		Tile.Digest
	)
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

	if let Some(Parent) = File.parent() {
		std::fs::create_dir_all(Parent).map_err(|Error| Error.to_string())?;
	}

	std::fs::write(&File, &Text).map_err(|Error| Error.to_string())?;

	Ok("Written".into())
}
