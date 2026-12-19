//! # Water::Environment: ephemeral, role-scoped pnpm environments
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

	let Package:serde_json::Value =
		std::fs::read_to_string(Editor.join("package.json"))
			.map_err(|_| "Package_Missing".to_string())
			.and_then(|Text| {
				serde_json::from_str(&Text).map_err(|Error| Error.to_string())
			})?;

	let Object = |Key:&str| -> BTreeMap<String, String> {
		Package
			.get(Key)
			.and_then(|Item| Item.as_object())
			.map(|Map| {
				Map.iter()
					.filter_map(|(Name, Value)| {
						Value
							.as_str()
							.map(|Text| (Name.clone(), Text.to_string()))
					})
					.collect()
			})
			.unwrap_or_default()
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
		Types =
			std::fs::read_to_string(Editor.join("src").join("tsconfig.json"))
				.ok()
				.and_then(|Text| {
					serde_json::from_str::<serde_json::Value>(&Text).ok()
				})
				.and_then(|Value| {
					Value
						.pointer("/compilerOptions/types")
						.and_then(|Item| Item.as_array())
						.cloned()
				})
				.map(|Items| {
					Items
						.iter()
						.filter_map(|Item| {
							Item.as_str().map(|Text| Text.to_string())
						})
						.collect()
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
	let _ = std::fs::remove_dir_all(Out);

	std::fs::create_dir_all(Out).map_err(|Error| Error.to_string())?;

	let OutPackage = serde_json::json!({
		"dependencies": if Role == "development" { serde_json::json!({}) } else { serde_json::to_value(&Roots).unwrap_or_default() },
		"devDependencies": if Role == "development" { serde_json::to_value(&Roots).unwrap_or_default() } else { serde_json::json!({}) },
		"name": format!("water-environment-{}", Role),
		"private": true,
		"version": "1.0.0"
	});

	std::fs::write(
		Out.join("package.json"),
		serde_json::to_string_pretty(&OutPackage).unwrap_or_default(),
	)
	.map_err(|Error| Error.to_string())?;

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

		if let Ok(Items) = std::fs::read_dir(Out.join("node_modules")) {
			for Item in Items.flatten() {
				let Name = Item.file_name().to_string_lossy().to_string();

				if Name.starts_with('.') {
					continue;
				}

				if Name.starts_with('@') {
					if let Ok(Scoped) = std::fs::read_dir(Item.path()) {
						Installed += Scoped.flatten().count();
					}
				} else {
					Installed += 1;
				}
			}
		}
	}

	if Role == "development" {
		let EditorAbs = std::fs::canonicalize(Editor)
			.unwrap_or_else(|_| Editor.to_path_buf());

		std::fs::write(
			Out.join("Stubs.d.ts"),
			"declare module \"electron\";\ndeclare module \
			 \"original-fs\";\ndeclare namespace Electron { type \
			 CrossProcessExports = any; }\n",
		)
		.map_err(|Error| Error.to_string())?;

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

		std::fs::write(
			Out.join("tsconfig.json"),
			serde_json::to_string_pretty(&Tsconfig).unwrap_or_default(),
		)
		.map_err(|Error| Error.to_string())?;
	}

	let Manifest = serde_json::json!({ "editor": Editor.to_string_lossy(), "ephemeral": true, "installed": Installed, "names": Roots.keys().collect::<Vec<_>>(), "role": Role, "roots": Roots.len() });

	std::fs::write(
		Out.join("Manifest.json"),
		serde_json::to_string_pretty(&Manifest).unwrap_or_default(),
	)
	.map_err(|Error| Error.to_string())?;

	Ok(Installed)
}
