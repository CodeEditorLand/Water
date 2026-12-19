//! # Repository::Write: write a tile row
//!
//! ## What this is
//!
//! Renders a tile to canonical JSON, applies `Repository::Merge` against the
//! existing file and writes it when changed: `Written`, `Unchanged` or
//! `Digest_Conflict`.
//!
//! ## What it refuses
//!
//! - A conflicting row: refused by `Repository::Merge`.

/// Renders a tile to canonical JSON text.
pub fn Canonical(Tile:&crate::Tile::Struct) -> String {
	let Parent = match &Tile.Parent {
		Some(Item) => format!("\"{}\"", Item),
		None => "null".into(),
	};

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
		Parent,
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
	let Existing = std::fs::read_to_string(&File).ok();
	let Changed = crate::Repository::Merge::Fn(Existing.as_deref(), &Text)?;

	if !Changed {
		return Ok("Unchanged".into());
	}

	if let Some(Parent) = File.parent() {
		std::fs::create_dir_all(Parent).map_err(|Error| Error.to_string())?;
	}

	std::fs::write(&File, Text).map_err(|Error| Error.to_string())?;

	Ok("Written".into())
}
