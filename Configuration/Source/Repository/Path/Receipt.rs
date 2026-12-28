//! # LibraryWater::Repository::Path::Receipt: receipt row path
//!
//! ## Contract
//!
//! - `Fn(Root, ID) -> std::path::PathBuf`: returns
//!   `Root/receipts/<slug(ID)>.json`, slugging `/`, `:` and `.`.
//!
//! ## Limits
//!
//! - Total path construction; does not create directories.

/// Path for a receipt row.
pub fn Fn(Root:&std::path::Path, ID:&str) -> std::path::PathBuf {

	Root.join("receipts")
		.join(format!("{}.json", Spatial::Path::Slug::Fn(ID, &['/', ':', '.'])))
}
