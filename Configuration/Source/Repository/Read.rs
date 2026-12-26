//! # LibraryWater::Repository::Read: read a tile row
//!
//! ## Contract
//!
//! - `Fn(Repository:&crate::Repository::Handle::Struct, Route:&str,
//!   Surface:&str) -> Option<String>`: looks up key `"<Route>/<Surface>"` in
//!   the redb `Tile` table; if found, returns its stored text; otherwise
//!   returns the content of the projection file at
//!   `Repository::Path::Fn::Fn(Root, Route, Surface)` via
//!   `File::Read_Optional`.
//! - Refuses nothing: returns `None` when the row is absent, and any database,
//!   table, or read error falls through to the file fallback (mechanism:
//!   `Option`/`match`).
//!
//! ## Limits
//!
//! - Does not distinguish a missing row from a database failure or a missing
//!   projection file.
//! - Reads only tile rows, not receipts, and does not parse JSON or verify
//!   `Digest`.

/// Reads a tile row as text, if present.
pub fn Fn(
	Repository:&crate::Repository::Handle::Struct,

	Route:&str,

	Surface:&str,
) -> Option<String> {

	if let Ok(DB) = crate::Repository::Database::Fn(&Repository.Root) {
		if let Ok(Read) = DB.begin_read() {
			if let Ok(Table) =
				Read.open_table(crate::Repository::Table::Tile::Const)

			{
				if let Ok(Some(Item)) =
					Table.get(format!("{}/{}", Route, Surface).as_str())

				{
					return Some(Item.value().to_string());
				}
			}
		}
	}

	Hosted::File::ReadOptional::Fn(&crate::Repository::Path::Fn::Fn(
		&Repository.Root,

		Route,

		Surface,
	))
}

use redb::{ReadableDatabase, ReadableTable};
