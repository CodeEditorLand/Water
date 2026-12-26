//! # LibraryWater::Repository::Path::Fn: base tile row path
//!
//! ## Contract
//!
//! - `Fn(Root, Route, Surface) -> std::path::PathBuf`: returns
//!   `Root/Tile/<Route>/<slug(Surface)>.json`, slugging `/`, `.` and `$`
//!   through `Spatial::Path::Slug::Fn`.
//!
//! ## Limits
//!
//! - Total path construction; does not create directories or validate `Route`.

/// Returns the projection path for a base tile row.
pub fn Fn(
	Root:&std::path::Path,

	Route:&str,

	Surface:&str,
) -> std::path::PathBuf {

	Root.join("Tile").join(Route).join(format!(
		"{}.json",

		Spatial::Path::Slug::Fn(Surface, &['/', '.', '$'])
	))
}
