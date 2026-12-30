//! # CLI::Run::Collect: recursive tree walk for the emit check
//!
//! ## Contract
//!
//! - `Fn(Root:&Path, Dir:&Path, Each:&mut impl FnMut(String, Vec<u8>)) ->
//!   Result<(), String>`: walks `Dir` recursively and calls `Each` with the
//!   slash-normalised path relative to `Root` and the file bytes.
//!
//! ## Limits
//!
//! - Skips unreadable directories and files silently.

pub(super) fn Fn(
	Root:&Path,

	Dir:&Path,

	Each:&mut impl FnMut(String, Vec<u8>),
) -> Result<(), String> {

	let Entries = match std::fs::read_dir(Dir) {
		Ok(Entries) => Entries,

		Err(_) => return Ok(()),
	};

	for Entry in Entries.flatten() {
		let At = Entry.path();

		let Ok(File_Type) = Entry.file_type() else {
			continue;
		};

		if File_Type.is_dir() {
			super::Collect::Fn(Root, &At, Each)?;

			continue;
		}

		// Slash-normalised so the diff rows read the same on every host.
		let Relative = Spatial::Path::Slash::Fn(
			&At.strip_prefix(Root).unwrap_or(&At).to_string_lossy(),
		);

		if let Ok(Bytes) = std::fs::read(&At) {
			Each(Relative, Bytes);
		}
	}

	Ok(())
}

use std::path::Path;
