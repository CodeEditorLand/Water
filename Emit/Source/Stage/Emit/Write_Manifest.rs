//! # Emit::Emit::Write_Manifest: clean stale files and record typed emit state
//!
//! ## Contract
//!
//! - `Fn(Out, Element_Root, Producer, Emitted) -> Result<(), String>`:
//!   resolves the Land root from the Element tree, computes the tree key as the
//!   slash-normalized path of `Out` relative to the Land root
//!   (`Spatial::Path::Relative_Or::Fn`, for example
//!   `Element/Mountain/Configuration/Generated/Water`), removes stale files
//!   recorded in the previous typed
//!   `Store::Derived::Kind::WaterEmitState` rows of that tree that are not in
//!   `Emitted`, and replaces that tree's rows in `Target/Knowledge.redb` with
//!   one typed row per emitted file; never touches files that were not
//!   recorded.
//! - Refuses a tree outside an `Element` directory (`Land_Root_Missing`) and
//!   the typed state read/write failure from `Previous_State::Fn` /
//!   `Write_State::Fn` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A failed stale-file removal is ignored; only safe relative paths are
//!   removed.
//! - Rows of other generated trees in the same kind are preserved; the kind is
//!   published as one read-modify-replace set, so concurrent Emit runs for
//!   different trees are not serialized.

/// Remove stale files recorded in the previous typed emit state that are not
/// in `Emitted` and record the new emitted set; never touches files that were
/// not recorded.
pub(crate) fn Fn(
	Out:&std::path::Path,

	Element_Root:&std::path::Path,

	Producer:&str,

	Emitted:&BBTreeSet<String>,
) -> Result<(), String> {
	let Land_Root = Element_Root
		.ancestors()
		.find(|Ancestor| {
			Ancestor.file_name() == Some(std::ffi::OsStr::new("Element"))
		})
		.and_then(|Element_Dir| Element_Dir.parent())
		.ok_or_else(|| {
			format!(
				"Land_Root_Missing: {} is not under an Element directory",
				Element_Root.display()
			)
		})?
		.to_path_buf();

	let Tree = Spatial::Path::Relative_Or::Fn(&Land_Root, Out);

	let Store_Path =
		Land_Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Previous = Previous_State::Fn(&Store_Path, &Tree)?;

	for Stale in Previous.iter() {
		if Emitted.contains(Stale) || !Safe_Relative::Fn(Stale) {
			continue;
		}

		let _ = std::fs::remove_file(Out.join(Stale));
	}

	Write_State::Fn(&Store_Path, &Tree, Producer, Emitted)
}

use bbtree::unsync::BBTreeSet;

use super::Support::State::{
	Previous_State,
	Safe_Relative,
	Write_State,
};
