//! # Repository::Read: read a tile row
//!
//! ## What this is
//!
//! Reads the row from the `Tiles` table of `<Root>/Water.redb` first, falling
//! back to the projection file.
//!
//! ## What it refuses
//!
//! - Nothing: an absent row is `None`.

use redb::{ReadableDatabase, ReadableTable};

/// Reads a tile row as text, if present.
pub fn Fn(
	Repository:&crate::Repository::Struct,
	Route:&str,
	Surface:&str,
) -> Option<String> {
	let Key = format!("{}/{}", Route, Surface);

	if let Ok(Db) = crate::Repository::Database::Fn(&Repository.Root) {
		if let Ok(Read) = Db.begin_read() {
			if let Ok(Table) = Read.open_table(crate::Repository::Table::Tiles)
			{
				if let Ok(Some(Item)) = Table.get(Key.as_str()) {
					return Some(Item.value().to_string());
				}
			}
		}
	}

	let File = crate::Repository::Path::Fn(&Repository.Root, Route, Surface);

	std::fs::read_to_string(File).ok()
}
