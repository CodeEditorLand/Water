//! # WaterEnvironment::Environment: ephemeral, role-scoped pnpm environments
//!
//! ## What this is
//!
//! Provisions a throwaway environment for one role from `<Editor>/package.json`
//! (and `src/tsconfig.json` for `development`): the out directory is wiped and
//! recreated on every call, a minimal `package.json` is written, **pnpm**
//! installs it (`pnpm install --ignore-scripts --lockfile=false
//! --prefer-offline`), and `Manifest.json` (+ `tsconfig.json` for
//! `development`) is written. Nothing survives the run unless the caller keeps
//! the directory; the Editor tree is never modified.
//!
//! ## What it refuses
//!
//! - A missing `package.json`: `Package_Missing`.
//! - An unknown role: `Role_Unknown`.
//! - A failing `pnpm install`: `Install_Failed`.

use std::{collections::BTreeMap, path::Path, process::Command};

/// Wipes `Out`, provisions `Role` there with pnpm, returns installed count.
pub fn Fn(Editor:&Path, Out:&Path, Role:&str) -> Result<usize, String> {
	if !matches!(Role, "production" | "development" | "extension") {
		return Err("Role_Unknown".into());
	}

	let Text = crate::File::Read(&Editor.join("package.json"))
		.map_err(|_| "Package_Missing".to_string())?;

	let Package:serde_json::Value = Tabular::JSON::Parse(&Text)?;

	let Object = |Key:&str| -> BTreeMap<String, String> {
		Tabular::JSON::String_Map(&Package, Key)
	};

	let Dependencies = Object("dependencies");

	let Dev = Object("devDependencies");

	let Optional = Object("optionalDependencies");

	let mut Roots:BTreeMap<String, String> = BTreeMap::new();

	let mut Types:Vec<String> = Vec::new();

	if Role == "production" {
		for (Name, Version) in Dependencies.iter().chain(Optional.iter()) {
			Roots.insert(Name.clone(), Version.clone());
		}
	} else if Role == "development" {
		Types = crate::JSON::Read_Optional(&Editor.join("src").join("tsconfig.json"))
			.and_then(|Value| {
				Value
					.pointer("/compilerOptions/types")
					.map(Tabular::JSON::Strings_Of)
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

	// Ephemeral: always start from an empty directory.
	crate::File::Clear(Out)?;

	let OutPackage = serde_json::json!({
		"dependencies": if Role == "development" { serde_json::json!({}) } else { serde_json::to_value(&Roots).unwrap_or_default() },
		"devDependencies": if Role == "development" { serde_json::to_value(&Roots).unwrap_or_default() } else { serde_json::json!({}) },
		"name": format!("water-environment-{}", Role),
		"private": true,
		"version": "1.0.0"
	});

	crate::JSON::Write(&Out.join("package.json"), &OutPackage)?;

	let mut Installed = 0usize;

	if !Roots.is_empty() {
		let Status = Command::new("pnpm")
			.arg("install")
			.arg("--ignore-scripts")
			.arg("--lockfile=false")
			.arg("--prefer-offline")
			.current_dir(Out)
			.status()
			.map_err(|Error| Error.to_string())?;

		if !Status.success() {
			return Err("Install_Failed".into());
		}

		for Item in crate::Walk::Entries(&Out.join("node_modules")) {
			let Name = Item.file_name().map(|Each| Each.to_string_lossy().to_string()).unwrap_or_default();

			if Name.starts_with('.') {
				continue;
			}

			if Name.starts_with('@') {
				Installed += crate::Walk::Entries(&Item).len();
			} else {
				Installed += 1;
			}
		}
	}

	if Role == "development" {
		let EditorAbs = crate::File::Canonical(Editor);

		crate::File::Write(
			&Out.join("Stubs.d.ts"),
			"declare module \"electron\";\ndeclare module \"original-fs\";\ndeclare namespace Electron { type CrossProcessExports = any; }\n",
		)?;

		let SourceInclude =
			format!("{}/**/*.ts", EditorAbs.join("src").display());

		let Tsconfig = serde_json::json!({
			"compilerOptions": {
				"noEmit": true,
				"rootDir": EditorAbs.join("src").to_string_lossy(),
				"typeRoots": ["./node_modules/@types", "./node_modules"],
				"types": Types
			},
			"exclude": ["**/test/**", "**/*.test.ts"],
			"extends": EditorAbs.join("src").join("tsconfig.json").to_string_lossy(),
			"include": [SourceInclude, "Stubs.d.ts"]
		});

		crate::JSON::Write(&Out.join("tsconfig.json"), &Tsconfig)?;
	}

	let Manifest = serde_json::json!({ "editor": Editor.to_string_lossy(), "ephemeral": true, "installed": Installed, "names": Roots.keys().collect::<Vec<_>>(), "role": Role, "roots": Roots.len() });

	crate::JSON::Write(&Out.join("Manifest.json"), &Manifest)?;

	Ok(Installed)
}
