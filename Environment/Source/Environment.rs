//! # WaterEnvironment::Environment: ephemeral, role-scoped pnpm environments
//!
//! ## What this is
//!
//! Provisions a throwaway environment for one role from `<Editor>/package.json`
//! (and `src/tsconfig.json` for `development`): the out directory is wiped and
//! recreated on every call, a minimal `package.json` is written, **pnpm**
//! installs it (`pnpm install --ignore-scripts --lockfile=false
//! --prefer-offline`), and `Manifest.json` (+ `tsconfig.json` and `Stubs.d.ts`
//! for `development`) is written. Nothing survives the run unless the caller
//! keeps the directory; the Editor tree is never modified.
//!
//! `Manifest.json` records the provisioned role, every supported role
//! (`roles`), the resolved dependency roots (`roots`, name -> version), the
//! installed package count, and whether the environment is ephemeral.
//!
//! ## What it refuses
//!
//! - A missing `package.json`: `Package_Missing`.
//! - An unknown role: `Role_Unknown`.
//! - A failing `pnpm install`: `Install_Failed`.

use std::{collections::BTreeMap, path::Path, process::Command};

use Hosted::{File, JSON, Walk};

/// Roles an environment can be provisioned for.
pub const Roles:[&str; 3] = ["production", "development", "extension"];

/// Type declarations stubbed for the `development` environment.
fn Stubs() -> &'static str {
	"declare module \"electron\";\ndeclare module \"original-fs\";\ndeclare \
	 namespace Electron { type CrossProcessExports = any; }\n"
}

/// The generated `tsconfig.json` for `development`: extends the Editor's
/// `src/tsconfig.json`, pins canonical `rootDir`, resolves types from
/// `./node_modules` and `./node_modules/@types`, excludes tests, and includes
/// the `Stubs.d.ts` declarations.
fn Development_Tsconfig(EditorAbs:&Path, Types:&[String]) -> serde_json::Value {
	let Source = EditorAbs.join("src");

	serde_json::json!({
		"compilerOptions": {
			"noEmit": true,
			"rootDir": Source.to_string_lossy(),
			"typeRoots": ["./node_modules/@types", "./node_modules"],
			"types": Types
		},
		"exclude": ["**/test/**", "**/*.test.ts", "**/*.spec.ts"],
		"extends": Source.join("tsconfig.json").to_string_lossy(),
		"include": [format!("{}/**/*.ts", Source.display()), "Stubs.d.ts"]
	})
}

/// The `Manifest.json` written for a provisioned environment.
fn Manifest(
	EditorAbs:&Path,

	Role:&str,

	Installed:usize,

	Roots:&BTreeMap<String, String>,
) -> serde_json::Value {
	serde_json::json!({
		"editor": EditorAbs.to_string_lossy(),
		"ephemeral": true,
		"installed": Installed,
		"names": Roots.keys().collect::<Vec<_>>(),
		"role": Role,
		"roles": Roles,
		"rootCount": Roots.len(),
		"roots": Roots
	})
}

/// Wipes `Out`, provisions `Role` there with pnpm, returns installed count.
pub fn Fn(Editor:&Path, Out:&Path, Role:&str) -> Result<usize, String> {
	if !Roles.contains(&Role) {
		return Err("Role_Unknown".into());
	}

	let Text = File::Read(&Editor.join("package.json"))
		.map_err(|_| "Package_Missing".to_string())?;

	let Package:serde_json::Value = JSON::Parse(&Text)?;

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
		Types = JSON::Read_Optional(&Editor.join("src").join("tsconfig.json"))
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

	let EditorAbs = File::Canonical(Editor);

	// Ephemeral: always start from an empty directory.
	File::Clear(Out)?;

	let OutPackage = serde_json::json!({
		"dependencies": if Role == "development" { serde_json::json!({}) } else { serde_json::to_value(&Roots).unwrap_or_default() },
		"devDependencies": if Role == "development" { serde_json::to_value(&Roots).unwrap_or_default() } else { serde_json::json!({}) },
		"name": format!("water-environment-{}", Role),
		"private": true,
		"version": "1.0.0"
	});

	JSON::Write(&Out.join("package.json"), &OutPackage)?;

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

		for Item in Walk::Entries(&Out.join("node_modules")) {
			let Name = Item
				.file_name()
				.map(|Each| Each.to_string_lossy().to_string())
				.unwrap_or_default();

			if Name.starts_with('.') {
				continue;
			}

			if Name.starts_with('@') {
				Installed += Walk::Entries(&Item).len();
			} else {
				Installed += 1;
			}
		}
	}

	if Role == "development" {
		File::Write(&Out.join("Stubs.d.ts"), Stubs())?;

		JSON::Write(
			&Out.join("tsconfig.json"),
			&Development_Tsconfig(&EditorAbs, &Types),
		)?;
	}

	JSON::Write(
		&Out.join("Manifest.json"),
		&Manifest(&EditorAbs, Role, Installed, &Roots),
	)?;

	Ok(Installed)
}

#[cfg(test)]
mod Tests {
	use std::sync::atomic::{AtomicUsize, Ordering};

	use super::*;

	static Counter:AtomicUsize = AtomicUsize::new(0);

	fn Scratch(Name:&str) -> std::path::PathBuf {
		let Dir = std::env::temp_dir().join(format!(
			"WaterEnvironment-{}-{}-{}",
			std::process::id(),
			Name,
			Counter.fetch_add(1, Ordering::SeqCst)
		));

		let _ = std::fs::remove_dir_all(&Dir);

		File::Ensure(&Dir).unwrap();

		Dir
	}

	#[test]
	fn Role_Unknown() {
		let Root = Scratch("role");

		assert_eq!(
			Fn(&Root, &Root.join("Out"), "unknown"),
			Err("Role_Unknown".into())
		);

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[test]
	fn Package_Missing() {
		let Root = Scratch("package");

		assert_eq!(
			Fn(&Root, &Root.join("Out"), "development"),
			Err("Package_Missing".into())
		);

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[test]
	fn Extension_Manifest_Records_Roles_And_Roots() {
		let Root = Scratch("extension");

		let Editor = Root.join("Editor");

		File::Ensure(&Editor).unwrap();

		JSON::Write(
			&Editor.join("package.json"),
			&serde_json::json!({ "dependencies": { "minimist": "^1.2.8" } }),
		)
		.unwrap();

		let Out = Root.join("Out");

		assert_eq!(Fn(&Editor, &Out, "extension"), Ok(0));

		let Manifest:serde_json::Value =
			JSON::Read(&Out.join("Manifest.json")).unwrap();

		assert_eq!(Manifest["role"].as_str(), Some("extension"));

		assert_eq!(
			Manifest["roles"],
			serde_json::json!(["production", "development", "extension"])
		);

		assert!(Manifest["roots"].is_object());

		assert_eq!(Manifest["rootCount"].as_u64(), Some(0));

		assert_eq!(Manifest["ephemeral"].as_bool(), Some(true));

		assert!(Out.join("package.json").is_file());

		assert!(!Out.join("tsconfig.json").exists());

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[test]
	fn Development_Tsconfig_Contract() {
		let Root = Scratch("tsconfig");

		let Editor = Root.join("Editor");

		File::Ensure(&Editor.join("src")).unwrap();

		let EditorAbs = File::Canonical(&Editor);

		let Config = Development_Tsconfig(&EditorAbs, &["node".to_string()]);

		let Expected = EditorAbs.join("src");

		assert_eq!(
			Config["extends"].as_str(),
			Some(Expected.join("tsconfig.json").to_string_lossy().as_ref())
		);

		assert_eq!(
			Config["compilerOptions"]["rootDir"].as_str(),
			Some(Expected.to_string_lossy().as_ref())
		);

		let TypeRoots =
			Config["compilerOptions"]["typeRoots"].as_array().unwrap();

		assert!(
			TypeRoots
				.iter()
				.any(|Each| Each.as_str() == Some("./node_modules"))
		);

		assert!(
			TypeRoots
				.iter()
				.any(|Each| Each.as_str() == Some("./node_modules/@types"))
		);

		let Exclude = Config["exclude"].as_array().unwrap();

		assert!(Exclude.iter().any(|Each| {
			Each.as_str().is_some_and(|Text| Text.contains("test"))
		}));

		let Include = Config["include"].as_array().unwrap();

		assert!(Include.iter().any(|Each| Each.as_str() == Some("Stubs.d.ts")));

		assert!(Stubs().contains("declare module \"electron\""));

		assert!(Stubs().contains("declare module \"original-fs\""));

		let _ = std::fs::remove_dir_all(&Root);
	}
}
