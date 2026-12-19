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
//!    even when the build fails;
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
//! The CLI module (`Configuration/Source/Node.rs`) includes it as a submodule
//! (`#[path = "../../Node/Build.rs"] pub mod Build;`) and can expose a
//! `Water node build <repo> <patch> <prefix>` verb. It reuses the existing
//! `Water::Node::Apply` and `Water::Node::Reset` owners instead of duplicating
//! git2 code.

use std::{
	path::{Path, PathBuf},
	process::Command,
};

/// Applies `Patch`, builds Node into `Prefix`, resets `Repo`, returns `node`.
pub fn Fn(Repo:&Path, Patch:&Path, Prefix:&Path) -> Result<PathBuf, String> {
	if !Repo.join("configure").is_file() {
		return Err("Repo_Invalid".into());
	}

	crate::Node::Apply(Repo, Patch)?;

	let Built = Build(Repo, Prefix);

	let Reset = crate::Node::Reset(Repo);

	Built?;

	Reset?;

	let Binary = Prefix.join("bin").join("node");

	if !Binary.is_file() {
		return Err("Node_Missing".into());
	}

	Ok(Binary)
}

fn Build(Repo:&Path, Prefix:&Path) -> Result<(), String> {
	crate::File::Ensure(Prefix)?;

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
