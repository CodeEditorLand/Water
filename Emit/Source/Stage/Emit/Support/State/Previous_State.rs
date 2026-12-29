//! # Emit::Emit::Support::State::Previous_State: previous emitted file list
//!
//! ## Contract
//!
//! - `Fn(Store_Path:&std::path::Path, Tree:&str) -> Result<BBTreeSet<String>,
//!   String>`: reads the `Store::Derived::Kind::WaterEmitState` rows of one
//!   generated tree from `Store_Path` and returns their `File` values; an
//!   absent store or absent kind yields an empty set, while a malformed store
//!   or row is refused.
//!
//! ## Limits
//!
//! - Reads only the `Tree`/`File` text columns; the row key is not parsed back
//!   into a path.

/// Reads the previous emitted file list of one generated tree from the typed
/// derived store; empty when the store or kind is absent.
pub(in super::super::super) fn Fn(
	Store_Path:&std::path::Path,

	Tree:&str,
) -> Result<BBTreeSet<String>, String> {
	if !Store_Path.is_file() {
		return Ok(BBTreeSet::new());
	}

	let Rows = Store::Derived::Read::Fn(
		Store_Path,
		Store::Derived::Kind::Enum::WaterEmitState,
	)?;

	let mut Files:BBTreeSet<String> = BBTreeSet::new();

	for Row in Rows.iter() {
		if super::Text_Of::Fn(Row, "Tree").as_deref() != Some(Tree) {
			continue;
		}

		if let Some(File) = super::Text_Of::Fn(Row, "File") {
			Files.insert(File);
		}
	}

	Ok(Files)
}

use bbtree::unsync::BBTreeSet;
