//! # Water::Environment: role-scoped npm environments provisioned from VS Code
//!
//! ## What this is
//!
//! Parses `<Editor>/package.json` + `package-lock.json`, selects a role's
//! dependency roots (`production` = dependencies + optionalDependencies;
//! `development` = the `types` of `src/tsconfig.json` as `@types/*` +
//! `@types/node`; `extension` = none), walks the lock v3 `packages` closure,
//! and writes `<Out>/package.json`, `<Out>/package-lock.json`,
//! `<Out>/Manifest.json` (and `<Out>/tsconfig.json` for `development`).
//!
//! ## What it refuses
//!
//! - A missing package.json/lock: `Package_Missing` / `Lock_Missing`.
//! - An unknown role: `Role_Unknown`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Generates the environment for `Role` into `Out`.
pub fn Fn(Editor:&Path, Out:&Path, Role:&str) -> Result<usize, String> {
	if !matches!(Role, "production" | "development" | "extension") {
		return Err("Role_Unknown".into());
	}

	let Package:serde_json::Value = std::fs::read_to_string(Editor.join("package.json"))
		.map_err(|_| "Package_Missing".to_string())
		.and_then(|Text| serde_json::from_str(&Text).map_err(|Error| Error.to_string()))?;
	let Lock:serde_json::Value = match std::fs::read_to_string(Editor.join("package-lock.json")) {
		Ok(Text) => serde_json::from_str(&Text).map_err(|Error| Error.to_string())?,

		Err(_) => {
			// No npm lock in the source tree (e.g. pnpm-lock.yaml): synthesize
			// one in the isolated output directory without touching the source.
			std::fs::create_dir_all(Out).map_err(|Error| Error.to_string())?;
			std::fs::copy(Editor.join("package.json"), Out.join("package.json")).map_err(|Error| Error.to_string())?;

			let Status = std::process::Command::new("npm")
				.arg("install")
				.arg("--package-lock-only")
				.arg("--ignore-scripts")
				.arg("--no-audit")
				.arg("--no-fund")
				.current_dir(Out)
				.status()
				.map_err(|Error| Error.to_string())?;

			if !Status.success() {
				return Err("Lock_Synth_Failed".into());
			}

			let Text = std::fs::read_to_string(Out.join("package-lock.json")).map_err(|_| "Lock_Missing".to_string())?;

			serde_json::from_str(&Text).map_err(|Error| Error.to_string())?
		},
	};

	let Packages = Lock.get("packages").and_then(|Item| Item.as_object()).cloned().unwrap_or_default();
	let mut Entries:BTreeMap<String, serde_json::Value> = BTreeMap::new();

	for (Key, Value) in Packages.iter() {
		if Key.is_empty() {
			continue;
		}

		let Name = Key.rsplit("node_modules/").next().unwrap_or(Key).to_string();

		Entries.insert(Name, Value.clone());
	}

	let Object = |Key:&str| -> BTreeMap<String, String> {
		Package
			.get(Key)
			.and_then(|Item| Item.as_object())
			.map(|Map| Map.iter().filter_map(|(Name, Value)| Value.as_str().map(|Text| (Name.clone(), Text.to_string()))).collect())
			.unwrap_or_default()
	};

	let Dependencies = Object("dependencies");
	let Dev = Object("devDependencies");
	let Optional = Object("optionalDependencies");
	let mut Roots:BTreeMap<String, String> = BTreeMap::new();

	if Role == "production" {
		for (Name, Version) in Dependencies.iter().chain(Optional.iter()) {
			Roots.insert(Name.clone(), Version.clone());
		}
	} else if Role == "development" {
		let Types:Vec<String> = std::fs::read_to_string(Editor.join("src").join("tsconfig.json"))
			.ok()
			.and_then(|Text| serde_json::from_str::<serde_json::Value>(&Text).ok())
			.and_then(|Value| Value.pointer("/compilerOptions/types").and_then(|Item| Item.as_array()).cloned())
			.map(|Items| Items.iter().filter_map(|Item| Item.as_str().map(|Text| Text.to_string())).collect())
			.unwrap_or_default();
		let mut Want:Vec<String> = Types.iter().map(|Name| if Name.starts_with("@types/") { Name.clone() } else { format!("@types/{}", Name) }).collect();

		Want.push("@types/node".into());

		for Name in Want {
			let Version = Entries.get(&Name).and_then(|Item| Item.get("version")).and_then(|Item| Item.as_str()).map(|Text| format!("={}", Text)).or_else(|| Dev.get(&Name).cloned()).or_else(|| Dependencies.get(&Name).cloned());

			if let Some(Version) = Version {
				Roots.insert(Name, Version);
			}
		}
	}

	let mut Kept:BTreeSet<String> = BTreeSet::new();
	let mut Queue:Vec<String> = Roots.keys().cloned().collect();

	while let Some(Name) = Queue.pop() {
		if !Kept.insert(Name.clone()) {
			continue;
		}

		if let Some(Entry) = Entries.get(&Name) {
			for Field in ["dependencies", "optionalDependencies", "peerDependencies"] {
				if let Some(Map) = Entry.get(Field).and_then(|Item| Item.as_object()) {
					for Child in Map.keys() {
						Queue.push(Child.clone());
					}
				}
			}
		}
	}

	let mut LockPackages:serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
	let mut OutDependencies:serde_json::Map<String, serde_json::Value> = serde_json::Map::new();

	for (Name, Version) in Roots.iter() {
		OutDependencies.insert(Name.clone(), serde_json::Value::String(Version.clone()));
	}

	let RootEntry = serde_json::json!({ "name": format!("water-environment-{}", Role), "version": "1.0.0", "dependencies": if Role == "development" { serde_json::json!({}) } else { serde_json::Value::Object(OutDependencies.clone()) }, "devDependencies": if Role == "development" { serde_json::Value::Object(OutDependencies.clone()) } else { serde_json::json!({}) } });
	LockPackages.insert(String::new(), RootEntry);

	for Name in Kept.iter() {
		if let Some(Entry) = Entries.get(Name) {
			let mut Trimmed = serde_json::Map::new();

			for Key in ["version", "resolved", "integrity", "license", "dependencies", "optionalDependencies", "peerDependencies", "dev", "optional", "peer", "bin", "engines", "os", "cpu"] {
				if let Some(Value) = Entry.get(Key) {
					Trimmed.insert(Key.to_string(), Value.clone());
				}
			}

			LockPackages.insert(format!("node_modules/{}", Name), serde_json::Value::Object(Trimmed));
		}
	}

	let OutPackage = serde_json::json!({
		"name": format!("water-environment-{}", Role),
		"version": "1.0.0",
		"private": true,
		"dependencies": if Role == "development" { serde_json::json!({}) } else { serde_json::Value::Object(OutDependencies.clone()) },
		"devDependencies": if Role == "development" { serde_json::Value::Object(OutDependencies.clone()) } else { serde_json::json!({}) }
	});
	let OutLock = serde_json::json!({ "name": format!("water-environment-{}", Role), "version": "1.0.0", "lockfileVersion": 3, "requires": true, "packages": LockPackages });
	let Manifest = serde_json::json!({ "role": Role, "editor": Editor.to_string_lossy(), "roots": Roots.len(), "packages": Kept.len(), "names": Kept.iter().collect::<Vec<_>>() });

	std::fs::create_dir_all(Out).map_err(|Error| Error.to_string())?;
	std::fs::write(Out.join("package.json"), serde_json::to_string_pretty(&OutPackage).unwrap_or_default()).map_err(|Error| Error.to_string())?;
	std::fs::write(Out.join("package-lock.json"), serde_json::to_string_pretty(&OutLock).unwrap_or_default()).map_err(|Error| Error.to_string())?;
	std::fs::write(Out.join("Manifest.json"), serde_json::to_string_pretty(&Manifest).unwrap_or_default()).map_err(|Error| Error.to_string())?;

	if Role == "development" {
		let Tsconfig = serde_json::json!({
			"extends": Editor.join("src").join("tsconfig.json").to_string_lossy(),
			"compilerOptions": { "types": Roots.keys().map(|Name| Name.trim_start_matches("@types/").to_string()).collect::<Vec<_>>(), "typeRoots": ["./node_modules/@types"], "noEmit": true }
		});

		std::fs::write(Out.join("tsconfig.json"), serde_json::to_string_pretty(&Tsconfig).unwrap_or_default()).map_err(|Error| Error.to_string())?;
	}

	Ok(Kept.len())
}
