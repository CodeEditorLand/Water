//! # LibraryWater::Repository::Path::Clone: clone tile row path
//!
//! ## Contract
//!
//! - `Fn(Root, Route, Surface, Depth) -> std::path::PathBuf`: returns
//!   `Root/Tile/<Route>/<slug(Surface)>@<Depth>.json`.
//!
//! ## Limits
//!
//! - Total path construction; does not create directories or validate `Route`.

/// Path for a clone tile row (`<base>@<depth>`).
pub fn Fn(
	Root:&std::path::Path,

	Route:&str,

	Surface:&str,

	Depth:u16,
) -> std::path::PathBuf {

	Root.join("Tile").join(Route).join(format!(
		"{}@{}.json",

		Spatial::Path::Slug::Fn(Surface, &['/', '.', '$']),

		Depth
	))
}
