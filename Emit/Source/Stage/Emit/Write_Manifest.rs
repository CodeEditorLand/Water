//! # Emit::Emit::Write_Manifest: clean stale files and write the manifest
//!
//! ## Contract
//!
//! - `Fn(Out, Emitted) -> Result<(), String>`: removes stale files recorded in
//!   the previous manifest that are not in `Emitted` and writes the new
//!   manifest; never touches files that were not in the manifest.
//! - Refuses the manifest write failure from `Write::Fn` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A failed stale-file removal is ignored; only safe relative paths are
//!   removed.

/// Remove stale files recorded in the previous manifest that are not in
/// `Emitted` and write the new manifest; never touches files that were not in
/// the manifest.
pub(crate) fn Fn(
	Out:&std::path::Path,

	Emitted:&BBTreeSet<String>,
) -> Result<(), String> {

	let ManifestPath = Out.join(Manifest::Const);

	let Previous = Previous_Manifest::Fn(&ManifestPath);

	for Stale in Previous.iter() {
		if Emitted.contains(Stale) || !Safe_Relative::Fn(Stale) {
			continue;
		}

		let _ = std::fs::remove_file(Out.join(Stale));
	}

	crate::Write::Fn(&ManifestPath, &Manifest_Text::Fn(Emitted))
}

use bbtree::unsync::BBTreeSet;

use super::Support::Manifests::{
	Manifest,
	Manifest_Text,
	Previous_Manifest,
	Safe_Relative,
};
