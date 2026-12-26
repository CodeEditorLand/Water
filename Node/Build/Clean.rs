//! # Node::Build::Clean: remove the patch's untracked surveyor file
//!
//! ## Contract
//!
//! - `Fn(Repo)`: removes `lib/surveyor.js` and ignores a missing file; keeps
//!   the file when the current HEAD already tracks it (patch committed).
//!
//! ## Limits
//!
//! - Does not remove any other untracked file.

/// Removes the untracked file added by `Patch/Node.patch`; `checkout_head`
/// restores tracked files but leaves new untracked files behind. Keeps the
/// file when the current HEAD already tracks it (patch committed).
pub fn Fn(Repo:&Path) {

	if !Tracked::Fn(Repo) {
		let _ = std::fs::remove_file(Repo.join("lib").join("surveyor.js"));
	}
}

use std::path::Path;

use super::Support::Git::Tracked;
