//! # Node::Build: apply the Node patch, build, and provision `node`
//!
//! ## Contract
//!
//! - `Fn(Repo, Patch, Prefix) -> Result<PathBuf, String>`: checks `Repo` holds
//!   `configure`, applies `Patch` with git2 (never shell git), runs
//!   `./configure --prefix=<Prefix> --without-npm`, `make -j<N>` and `make
//!   install` in `Repo` through `std::process::Command` (external build tools
//!   only), resets `Repo` to HEAD with git2 (`checkout_head`) and removes the
//!   patch's untracked `lib/surveyor.js` (git checkout does not delete
//!   untracked files), and returns the installed binary `<Prefix>/bin/node`.
//! - `Clean(Repo)`: removes `lib/surveyor.js` and ignores a missing file.
//! - `MUST` reset and clean `Repo` even when the build fails.
//! - Refuses a checkout without `configure` (`Repo_Invalid`), an unreadable
//!   `Patch` (`Patch_Missing`), a patch or reset that fails (the git2 error
//!   text), a failing configure/make/install (`Configure_Failed`,
//!   `Build_Failed`, `Install_Failed`) and a build that produced no binary
//!   (`Node_Missing`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Declared at the crate root through `#[path = "../Build.rs"] pub mod
//!   Build;` in `Source/Library.rs`, beside `Patch/Node.patch`; the git2
//!   apply/reset helpers are local so `Node` does not depend on `Water`.
//! - Does not pass extra configure or make arguments beyond those above.
//! - Does not remove any untracked file other than `lib/surveyor.js`.

use std::{
	path::{Path, PathBuf},
	process::Command,
};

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

	Apply(Repo, Patch)?;

	let Built = Build(Repo, Prefix);

	let Reset = Reset(Repo);

	Clean(Repo);

	Built?;

	Reset?;

	let Binary = Canonical(Prefix).join("bin").join("node");

	if !Binary.is_file() {
		return Err("Node_Missing".into());
	}

	Ok(Binary)
}

/// Removes the untracked file added by `Patch/Node.patch`; `checkout_head`
/// restores tracked files but leaves new untracked files behind. Keeps the
/// file when the current HEAD already tracks it (patch committed).
pub fn Clean(Repo:&Path) {
	let Tracked = git2::Repository::open(Repo)
		.ok()
		.and_then(|Repo| Repo.head().ok())
		.and_then(|Head| Head.peel_to_tree().ok())
		.and_then(|Tree| {
			Tree.get_path(Path::new("lib/surveyor.js")).ok().map(|_| ())
		})
		.is_some();

	if !Tracked {
		let _ = std::fs::remove_file(Repo.join("lib").join("surveyor.js"));
	}
}

/// Applies `Patch` to the repository at `Repo` with git2 (never shell git).
fn Apply(Repo:&Path, Patch:&Path) -> Result<(), String> {
	let mut Repo =
		git2::Repository::open(Repo).map_err(|Error| Error.to_string())?;

	let Bytes =
		std::fs::read(Patch).map_err(|_| "Patch_Missing".to_string())?;

	let mut Diff =
		git2::Diff::from_buffer(&Bytes).map_err(|Error| Error.to_string())?;

	Repo.apply(
		&Diff,
		git2::ApplyLocation::WorkDir,
		Some(&mut git2::ApplyOptions::new()),
	)
	.map_err(|Error| Error.to_string())
}

/// Resets the workdir of `Repo` to HEAD with git2.
fn Reset(Repo:&Path) -> Result<(), String> {
	let mut Repo =
		git2::Repository::open(Repo).map_err(|Error| Error.to_string())?;

	Repo.checkout_head(Some(git2::build::CheckoutBuilder::new().force()))
		.map_err(|Error| Error.to_string())
}

fn Ensure(Dir:&Path) -> Result<(), String> {
	std::fs::create_dir_all(Dir).map_err(|Error| Error.to_string())
}

fn Canonical(Path:&Path) -> PathBuf {
	std::fs::canonicalize(Path).unwrap_or_else(|_| Path.to_path_buf())
}

fn Build(Repo:&Path, Prefix:&Path) -> Result<(), String> {
	Ensure(Prefix)?;

	let Prefix = Canonical(Prefix);

	let Configure = Command::new("./configure")
		.arg(format!("--prefix={}", Prefix.display()))
		.arg("--without-npm")
		.current_dir(Repo)
		.status()
		.map_err(|Error| Error.to_string())?;

	if !Configure.success() {
		return Err("Configure_Failed".into());
	}

	let Jobs = std::thread::available_parallelism()
		.map(|Count| Count.get())
		.unwrap_or(1);

	let Compile = Command::new("make")
		.arg(format!("-j{}", Jobs))
		.current_dir(Repo)
		.status()
		.map_err(|Error| Error.to_string())?;

	if !Compile.success() {
		return Err("Build_Failed".into());
	}

	let Install = Command::new("make")
		.arg("install")
		.current_dir(Repo)
		.status()
		.map_err(|Error| Error.to_string())?;

	if !Install.success() {
		return Err("Install_Failed".into());
	}

	Ok(())
}
