//! # Water::Node::Build: apply the Node patch, build, and provision `node`
//!
//! ## What this is
//!
//! The Water-side build/provision helper for the custom Node. It:
//!
//! 1. checks the checkout looks like a Node tree (`configure` present);
//! 2. applies `Patch` with git2 (never shell git);
//! 3. runs `./configure --prefix=<Prefix> --without-npm`, `make -j<N>` and
//!    `make install` in `Repo` through `std::process::Command` (external build
//!    tools only);
//! 4. resets `Repo` to HEAD with git2 (`checkout_head`), even when the build
//!    fails, and removes the patch's untracked `lib/surveyor.js` (git checkout
//!    does not delete untracked files);
//! 5. returns the installed binary path `<Prefix>/bin/node`.
//!
//! ## What it refuses
//!
//! - A checkout without `configure`: `Repo_Invalid`.
//! - A patch that does not apply: the git2 error from `Water::Node::Apply`.
//! - A failing configure/make/install: `Configure_Failed` / `Build_Failed` /
//!   `Install_Failed`.
//! - A build that produced no binary: `Node_Missing`.
//!
//! ## Wiring
//!
//! This file lives beside the patch so `Node/**` owns the whole Node story.
//! The `WaterNode` crate includes it from `Source/Library.rs` as
//! `#[path = "../Build.rs"] pub mod Build;`. The git2 apply/reset helpers are
//! local so `WaterNode` does not depend on `Water` (which depends on
//! `WaterNode` for the `Water node-build` verb); the `Water` crate stays a
//! dev-dependency for the tests. The CLI calls `WaterNode::Build::Fn`.

use std::{
	path::{Path, PathBuf},
	process::Command,
};

/// Applies `Patch`, builds Node into `Prefix`, resets `Repo`, returns `node`.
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
/// restores tracked files but leaves new untracked files behind.
pub fn Clean(Repo:&Path) {
	let _ = std::fs::remove_file(Repo.join("lib").join("surveyor.js"));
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
