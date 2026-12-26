//! # Environment::Environment: ephemeral, role-scoped pnpm environments
//!
//! ## Contract
//!
//! - `Roles::Const: [&str; 3]` lists the supported roles: `production`,
//!   `development` and `extension`.
//! - `Fn(Editor:&Path, Out:&Path, Role:&str) -> Result<usize, String>`: clears
//!   `Out` and installs with `pnpm install --ignore-workspace --ignore-scripts
//!   --lockfile=false --prefer-offline` when there are roots, unless the
//!   existing `Out` is already up to date (`package.json`, `Manifest.json`
//!   role/editor/roots, every root package under `node_modules`, and for
//!   `development` the generated `Stubs.d.ts`/`tsconfig.json` all match), in
//!   which case pnpm is skipped and the recorded installed count returned;
//!   writes a minimal `package.json`, `Manifest.json`, and for `development`
//!   also `Stubs.d.ts` and `tsconfig.json`; returns the installed package
//!   count.
//! - `MUST` resolve the `pnpm` executable through `PATH` (honouring `PATHEXT`
//!   on Windows, where npm installs `pnpm` as a `.cmd` shim) so the child is
//!   found on every host.
//! - `MUST` derive roots from `<Editor>/package.json`: `production` takes
//!   `dependencies` and `optionalDependencies`; `development` takes `electron`,
//!   `@types/minimist`, `minimist` and the `types` entries from
//!   `src/tsconfig.json` (prefixed `@types/` unless they contain `/`) plus
//!   `@types/node`; `extension` has no roots.
//! - `MUST` write roots under `devDependencies` for `development`, else under
//!   `dependencies`.
//! - `MUST` record in `Manifest.json`: `editor`, `ephemeral`, `installed`,
//!   `names`, `role`, `roles`, `rootCount` and `roots`.
//! - `MUST NOT` modify the Editor tree.
//! - Refuses an unknown role (`Role_Unknown`), a missing
//!   `<Editor>/package.json` (`Package_Missing`), and a failing pnpm install
//!   (`Install_Failed`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Nothing survives the run unless the caller keeps `Out`; `Out` is cleared
//!   first on every rebuild. An up-to-date `Out` is reused in place, including
//!   any extra files a caller placed there.
//! - A pnpm spawn failure or a JSON/file error is returned as its error text,
//!   not wrapped in a code.

pub mod Development_Tsconfig;

pub mod Manifest;

mod Support;

#[cfg(test)]
mod Tests;

/// Wipes `Out`, provisions `Role` there with pnpm, returns installed count.
pub fn Fn(Editor:&Path, Out:&Path, Role:&str) -> Result<usize, String> {

	if !Support::Roles::Const.contains(&Role) {
		return Err("Role_Unknown".into());
	}

	let Text = File::Read::Fn(&Editor.join("package.json"))
		.map_err(|_| "Package_Missing".to_string())?;

	let Package:serde_json::Value = JSON::Parse::Fn(&Text)?;

	let Object = |Key:&str| -> BBTreeMap<String, String> {
		Tabular::Record::JSON::Field::String_Map::Fn(&Package, Key)
	};

	let Dependencies = Object("dependencies");

	let Dev = Object("devDependencies");

	let Optional = Object("optionalDependencies");

	let mut Roots:BBTreeMap<String, String> = BBTreeMap::new();

	let mut Types:Vec<String> = Vec::new();

	if Role == "production" {
		for (Name, Version) in Dependencies.iter().chain(Optional.iter()) {
			Roots.insert(Name.clone(), Version.clone());
		}
	} else if Role == "development" {
		Types =
			JSON::ReadOptional::Fn(&Editor.join("src").join("tsconfig.json"))
				.and_then(|Value| {
					Value
						.pointer("/compilerOptions/types")
						.map(Tabular::Record::JSON::Field::Strings_Of::Fn)
				})
				.unwrap_or_default();

		let mut Want:Vec<String> = Types
			.iter()
			.map(|Name| {
				if Name.contains('/') {
					Name.clone()
				} else {
					format!("@types/{}", Name)
				}
			})
			.collect();

		Want.push("@types/node".into());

		if let Some(Version) = Dev.get("electron").cloned() {
			Roots.insert("electron".into(), Version);
		}

		for Name in ["@types/minimist"] {
			if let Some(Version) = Dev.get(Name).cloned() {
				Roots.insert(Name.into(), Version);
			}
		}

		if let Some(Version) = Dependencies.get("minimist").cloned() {
			Roots.insert("minimist".into(), Version);
		}

		for Name in Want {
			let Version = Dev
				.get(&Name)
				.cloned()
				.or_else(|| Dependencies.get(&Name).cloned())
				.unwrap_or_else(|| "latest".to_string());

			Roots.insert(Name, Version);
		}
	}

	let EditorAbs = Support::Simplify::Fn(File::Canonical::Fn(Editor));

	let OutPackage = serde_json::json!({
		"dependencies": if Role == "development" { serde_json::json!({}) } else { serde_json::to_value(&Roots).unwrap_or_default() },
		"devDependencies": if Role == "development" { serde_json::to_value(&Roots).unwrap_or_default() } else { serde_json::json!({}) },
		"name": format!("water-environment-{}", Role),
		"private": true,
		"version": "1.0.0"
	});

	if let Some(Installed) = Support::Up_To_Date::Fn(
		Out,

		&OutPackage,

		Role,

		&EditorAbs,

		&Roots,

		&Types,
	) {
		return Ok(Installed);
	}

	// Ephemeral: always start from an empty directory when rebuilding.
	File::Clear::Fn(Out)?;

	JSON::Write::Fn(&Out.join("package.json"), &OutPackage)?;

	let mut Installed = 0usize;

	if !Roots.is_empty() {
		if !Command::new(Support::Pnpm_Program::Fn())
			.arg("install")
			.arg("--ignore-workspace")
			.arg("--ignore-scripts")
			.arg("--lockfile=false")
			.arg("--prefer-offline")
			.current_dir(Out)
			.status()
			.map_err(|Error| Error.to_string())?
			.success()

		{
			return Err("Install_Failed".into());
		}

		for Item in Walk::Entries::Fn(&Out.join("node_modules")) {
			let Name = Item
				.file_name()
				.map(|Each| Each.to_string_lossy().to_string())
				.unwrap_or_default();

			if Name.starts_with('.') {
				continue;
			}

			if Name.starts_with('@') {
				Installed += Walk::Entries::Fn(&Item).len();
			} else {
				Installed += 1;
			}
		}
	}

	if Role == "development" {
		File::Write::Fn(&Out.join("Stubs.d.ts"), Support::Stubs::Fn())?;

		JSON::Write::Fn(
			&Out.join("tsconfig.json"),

			&Development_Tsconfig::Fn(&EditorAbs, &Types),
		)?;
	}

	JSON::Write::Fn(
		&Out.join("Manifest.json"),

		&Manifest::Fn(&EditorAbs, Role, Installed, &Roots),
	)?;

	Ok(Installed)
}

use std::{
	path::{Path, PathBuf},
	process::Command,
};

use bbtree::unsync::BBTreeMap;

use Hosted::{File, JSON, Walk};
