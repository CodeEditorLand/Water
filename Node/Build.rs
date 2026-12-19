//! # Water::Node::Build: apply the Node patch, build, and provision `node`
//!
//! ## What this is
//!
//! The Water-side build/provision helper for the custom Node. It:
//!
//! 1. checks the checkout looks like a Node tree (`configure` present);
//! 2. applies `Patch` with `Water::Node::Apply` (git2, never shell git);
//! 3. runs `./configure --prefix=<Prefix> --without-npm`, `make -j<N>` and
//!    `make install` in `Repo` through `std::process::Command` (external build
//!    tools only);
//! 4. resets `Repo` to HEAD with `Water::Node::Reset` (git2 `checkout_head`),
//!    even when the build fails, and removes the patch's untracked
//!    `lib/surveyor.js` (git checkout does not delete untracked files);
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
//! `#[path = "../Build.rs"] pub mod Build;` and reuses the existing
//! `Water::Node::Apply` and `Water::Node::Reset` owners instead of duplicating
//! git2 code. A future `Water node build <repo> <patch> <prefix>` verb can call
//! `WaterNode::Build::Fn`.

use std::{
	path::{Path, PathBuf},
	process::Command,
};

/// Applies `Patch`, builds Node into `Prefix`, resets `Repo`, returns `node`.
pub fn Fn(Repo:&Path, Patch:&Path, Prefix:&Path) -> Result<PathBuf, String> {
	if !Repo.join("configure").is_file() {
		return Err("Repo_Invalid".into());
	}

	Water::Node::Apply(Repo, Patch)?;

	let Built = Build(Repo, Prefix);

	let Reset = Water::Node::Reset(Repo);

	Clean(Repo);

	Built?;

	Reset?;

	let Binary = Water::File::Canonical(Prefix).join("bin").join("node");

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

fn Build(Repo:&Path, Prefix:&Path) -> Result<(), String> {
	Water::File::Ensure(Prefix)?;

	let Prefix = Water::File::Canonical(Prefix);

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
