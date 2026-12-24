//! # Node::Build::Support::Toolchain::Build: configure and build Node

pub(in crate::Build) fn Fn(Repo:&Path, Prefix:&Path) -> Result<(), String> {
	Ensure::Fn(Prefix)?;

	let Prefix = Canonical::Fn(Prefix);

	let C = Compiler::Fn("CC", "cc");

	let CXX = Compiler::Fn("CXX", "c++");

	let Ninja = Ninja_Available::Fn();

	let mut Configure = Command::new("./configure");

	Configure
		.arg(format!("--prefix={}", Prefix.display()))
		.arg("--without-npm")
		.env("CC", &C)
		.env("CXX", &CXX)
		.current_dir(Repo);

	if Ninja {
		Configure.arg("--ninja");
	}

	// A spawn failure (for example `./configure` on a host that cannot execute
	// it) is a failed configure step, not an unlabelled OS error.
	if !Configure
		.status()
		.map_err(|_| "Configure_Failed".to_string())?
		.success()
	{
		return Err("Configure_Failed".into());
	}

	let Jobs = std::thread::available_parallelism()
		.map(|Count| Count.get())
		.unwrap_or(1);

	if !(match Ninja {
		true => {
			let mut Build = Command::new("ninja");

			Build
				.arg("-C")
				.arg("out/Release")
				.arg("node")
				.env("CC", &C)
				.env("CXX", &CXX)
				.current_dir(Repo);

			Build.status().map_err(|_| "Build_Failed".to_string())?
		},

		false => {
			let mut Build = Command::new("make");

			Build
				.arg("-C")
				.arg("out")
				.arg("node")
				.arg(format!("-j{}", Jobs))
				.env("CC", &C)
				.env("CXX", &CXX)
				.current_dir(Repo);

			Build.status().map_err(|_| "Build_Failed".to_string())?
		},
	})
	.success()
	{
		return Err("Build_Failed".into());
	}

	let Target = Prefix.join("bin").join("node");

	Ensure::Fn(&Prefix.join("bin"))?;

	std::fs::copy(&Repo.join("out").join("Release").join("node"), &Target)
		.map_err(|Error| Error.to_string())?;

	#[cfg(unix)]
	{
		let _ = std::fs::set_permissions(
			&Target,
			std::fs::Permissions::from_mode(0o755),
		);

		use std::os::unix::fs::PermissionsExt;
	}

	Ok(())
}

use std::{
	path::{Path, PathBuf},
	process::Command,
};

use super::{Canonical, Ensure};
use super::super::Tool::{Compiler, Ninja_Available};
