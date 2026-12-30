//! # Environment::Environment::Support::Root_Present: installed root package check
//!
//! ## Contract
//!
//! - `Fn(Out:&Path, Name:&str) -> bool`: whether the named root package exists
//!   under `Out/node_modules` (scoped names split on `/`).
//!
//! ## Limits
//!
//! - Checks directory existence only; it does not inspect package contents.

/// Whether the named root package exists under `Out/node_modules`.
pub(in super::super) fn Fn(Out:&Path, Name:&str) -> bool {

	let Modules = Out.join("node_modules");

	let Path = match Name.split_once('/') {
		Some((Scope, Package)) => Modules.join(Scope).join(Package),

		None => Modules.join(Name),
	};

	Path.is_dir()
}

use std::path::Path;
