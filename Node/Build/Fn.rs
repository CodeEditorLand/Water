//! # Node::Build::Fn: apply the patch, build and provision `node`
//!
//! ## Contract
//!
//! - `Fn(Repo, Patch, Prefix) -> Result<PathBuf, String>`: checks `Repo` holds
//!   `configure`, applies `Patch` with git2 (never shell git), runs
//!   `./configure --prefix=<Prefix> --without-npm`, `make -j<N>` and `make
//!   install` in `Repo` through `std::process::Command` (external build tools
//!   only), resets `Repo` to HEAD with git2 (`checkout_head`) and removes the
//!   patch's untracked `lib/surveyor.js`, and returns the installed binary
//!   `<Prefix>/bin/node`.
//! - `MUST` reset and clean `Repo` even when the build fails.
//! - Refuses a checkout without `configure` (`Repo_Invalid`), an unreadable
//!   `Patch` (`Patch_Missing`), a patch or reset that fails (the git2 error
//!   text), a failing configure/make/install (`Configure_Failed`,
//!   `Build_Failed`, `Install_Failed`) and a build that produced no binary
//!   (`Node_Missing`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not pass extra configure or make arguments beyond those above.
//! - Does not remove any untracked file other than `lib/surveyor.js`.

/// Applies `Patch`, builds Node into `Prefix`, resets `Repo`, returns `node`.
///
/// # Errors
///
/// Returns `Repo_Invalid` when `Repo/configure` is missing, `Patch_Missing`
/// when the patch cannot be read, the git2 error when applying or resetting
/// fails, `Configure_Failed` / `Build_Failed` / `Install_Failed` when a build
/// step exits non-zero, and `Node_Missing` when `<Prefix>/bin/node` is absent.
pub fn Fn(Repo:&Path, Patch:&Path, Prefix:&Path) -> Result<PathBuf, String> {
	if !Repo.join("configure").is_file() {
		return Err("Repo_Invalid".into());
	}

	if !Tracked::Fn(Repo) {
		Apply::Fn(Repo, Patch)?;
	}

	let Built = Build::Fn(Repo, Prefix);

	let Reset = Reset::Fn(Repo);

	Clean::Fn(Repo);

	Built?;

	Reset?;

	let Binary = Canonical::Fn(Prefix).join("bin").join("node");

	if !Binary.is_file() {
		return Err("Node_Missing".into());
	}

	Ok(Binary)
}

use std::path::{Path, PathBuf};

use super::Clean;
use super::Support::Git::{Apply, Reset, Tracked};
use super::Support::Toolchain::{Build, Canonical};
