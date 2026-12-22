//! # LibraryWater::Repository::Path: row key to file path
//!
//! ## Contract
//!
//! - `Fn(Root:&std::path::Path, Route:&str, Surface:&str) ->
//!   std::path::PathBuf`: returns `Root/Tile/<Route>/<slug(Surface)>.json`,
//!   slugging `/`, `.` and `$` through `Spatial::Path::Slug`.
//! - `Clone(Root:&std::path::Path, Route:&str, Surface:&str, Depth:u16) ->
//!   std::path::PathBuf`: returns
//!   `Root/Tile/<Route>/<slug(Surface)>@<Depth>.json`.
//! - `Receipt(Root:&std::path::Path, ID:&str) -> std::path::PathBuf`: returns
//!   `Root/receipts/<slug(ID)>.json`, slugging `/`, `:` and `.`.
//! - Refuses nothing: total path construction (mechanism: pure functions).
//!
//! ## Limits
//!
//! - Does not create directories, check path length, or detect slug collisions
//!   between different surfaces or ids.
//! - Joins `Route` verbatim as a path segment without validation or traversal
//!   checks.

/// Returns the projection path for a base tile row.
pub fn Fn(
	Root:&std::path::Path,

	Route:&str,

	Surface:&str,
) -> std::path::PathBuf {

	Root.join("Tile").join(Route).join(format!(
		"{}.json",

		Spatial::Path::Slug(Surface, &['/', '.', '$'])
	))
}

/// Path for a clone tile row (`<base>@<depth>`).
pub fn Clone(
	Root:&std::path::Path,

	Route:&str,

	Surface:&str,

	Depth:u16,
) -> std::path::PathBuf {

	Root.join("Tile").join(Route).join(format!(
		"{}@{}.json",

		Spatial::Path::Slug(Surface, &['/', '.', '$']),

		Depth
	))
}

/// Path for a receipt row.
pub fn Receipt(Root:&std::path::Path, ID:&str) -> std::path::PathBuf {

	Root.join("receipts")
		.join(format!("{}.json", Spatial::Path::Slug(ID, &['/', ':', '.'])))
}
