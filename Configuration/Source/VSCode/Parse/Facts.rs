//! # VSCode::Parse::Facts: locate Rest's declared fact directory
//!
//! ## Contract
//!
//! - `Fn(Repo:&Path) -> Option<PathBuf>`: walks `Repo`'s ancestors for
//!   `Element/Rest/Generated/Fact` and returns it only when
//!   `vscode-dts.json`, `vscode-protocol.json` and `vscode-schema.json` are
//!   all present.
//!
//! ## Limits
//!
//! - Returns the first matching ancestor only.

pub(super) fn Fn(Repo:&Path) -> Option<PathBuf> {
	for Ancestor in Repo.ancestors() {
		let Dir = Ancestor
			.join("Element")
			.join("Rest")
			.join("Generated")
			.join("Fact");

		if Dir.join("vscode-dts.json").is_file()
			&& Dir.join("vscode-protocol.json").is_file()
			&& Dir.join("vscode-schema.json").is_file()
		{
			return Some(Dir);
		}
	}

	None
}

use std::path::{Path, PathBuf};
