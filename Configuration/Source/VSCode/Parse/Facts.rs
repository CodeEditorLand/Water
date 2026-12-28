//! # VSCode::Parse::Facts: locate Rest's knowledge store
//!
//! ## Contract
//!
//! - `Fn(Repo:&Path) -> Option<PathBuf>`: walks `Repo`'s ancestors for
//!   `Target/Knowledge.redb` and returns it only when the typed
//!   `Store::Upstream::VSCodeDTS`, `Store::Upstream::VSCodeProtocolInventory`
//!   and `Store::Upstream::VSCodeSchemaMeta` rows are all published.
//!
//! ## Limits
//!
//! - Returns the first matching ancestor only.

pub(super) fn Fn(Repo:&Path) -> Option<PathBuf> {

	for Ancestor in Repo.ancestors() {
		let Store = Ancestor.join("Target").join("Knowledge.redb");

		if !Store.is_file() {
			continue;
		}

		let Dts = Store::Upstream::VSCodeDTS::Read(&Store)
			.is_ok_and(|Rows| !Rows.is_empty());

		let Protocol = Store::Upstream::VSCodeProtocolInventory::Read(&Store)
			.is_ok_and(|Rows| !Rows.is_empty());

		let Schema = Store::Upstream::VSCodeSchemaMeta::Read(&Store)
			.is_ok_and(|Rows| !Rows.is_empty());

		if Dts && Protocol && Schema {
			return Some(Store);
		}
	}

	None
}

use std::path::{Path, PathBuf};
