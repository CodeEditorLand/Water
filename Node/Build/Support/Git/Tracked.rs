//! # Node::Build::Support::Git::Tracked: whether HEAD tracks the surveyor file

/// Whether the current HEAD already tracks `lib/surveyor.js` (patch committed).
pub(in crate::Build) fn Fn(Repo:&Path) -> bool {

	git2::Repository::open(Repo)
		.ok()
		.map(|Repository| {
			Repository
				.head()
				.ok()
				.and_then(|Head| Head.peel_to_tree().ok())
				.and_then(|Tree| {
					Tree.get_path(Path::new("lib/surveyor.js")).ok().map(|_| ())
				})
				.is_some()
		})
		.unwrap_or(false)
}

use std::path::Path;
