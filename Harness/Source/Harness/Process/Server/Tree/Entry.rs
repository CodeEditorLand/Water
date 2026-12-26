//! # Harness::Harness::Process::Server::Tree::Entry: Entry
//!
//! ## Contract
//!
//! - Leaf `Entry` of `Harness::Harness::Process::Server::Tree`; the parent
//!   router contract applies.

/// Picks the server entry relative to `ServerRoot`.
///
/// # Errors
///
/// Returns `Server_Entry_Missing` when neither `serve.js` nor
/// `out/server-main.js` is a file.
pub fn Fn(ServerRoot:&Path) -> Result<String, String> {

	for Relative in ["serve.js", "out/server-main.js"] {
		if ServerRoot.join(Relative).is_file() {
			return Ok(Relative.to_string());
		}
	}

	Err("Server_Entry_Missing".into())
}

use std::path::Path;
