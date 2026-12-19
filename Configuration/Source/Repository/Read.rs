//! # Repository::Read: read a tile row
//!
//! ## What this is
//!
//! Reads the canonical JSON of a tile row by route and surface; `None` when
//! the row does not exist yet.
//!
//! ## What it refuses
//!
//! - Nothing: an unreadable file is treated as absent; the caller re-writes it.

/// Reads a tile row as text, if present.
pub fn Fn(
	Repository:&crate::Repository::Struct,
	Route:&str,
	Surface:&str,
) -> Option<String> {
	let File = crate::Repository::Path::Fn(&Repository.Root, Route, Surface);

	std::fs::read_to_string(File).ok()
}
