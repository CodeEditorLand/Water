//! # Repository::Path: row key to file path
//!
//! ## What this is
//!
//! Maps a tile to `tiles/<Route>/<slug(Surface)>.json` and a receipt to
//! `receipts/<slug(ID)>.json`; the path is the identity, so the slug is
//! deterministic and collision-free for the rows the loop writes.
//!
//! ## What it refuses
//!
//! - Nothing: `Fn` is total.

/// Path for a tile row.
pub fn Fn(
	Root:&std::path::Path,

	Route:&str,

	Surface:&str,
) -> std::path::PathBuf {
	Root.join("tiles").join(Route).join(format!("{}.json", Slug(Surface)))
}

/// Path for a clone tile row (`<base>@<depth>`).
pub fn Clone(
	Root:&std::path::Path,

	Route:&str,

	Surface:&str,

	Depth:u16,
) -> std::path::PathBuf {
	Root.join("tiles").join(Route).join(format!(
		"{}@{}.json",
		Slug(Surface),
		Depth
	))
}

fn Slug(Surface:&str) -> String { Surface.replace(['/', '.', '$'], "_") }

/// Path for a receipt row.
pub fn Receipt(Root:&std::path::Path, ID:&str) -> std::path::PathBuf {
	let Slug = ID.replace(['/', ':', '.'], "_");

	Root.join("receipts").join(format!("{}.json", Slug))
}
