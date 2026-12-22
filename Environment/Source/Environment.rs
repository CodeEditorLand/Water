//! # Environment::Environment: ephemeral, role-scoped pnpm environments
//!
//! ## Contract
//!
//! - `Roles: [&str; 3]` lists the supported roles: `production`, `development`
//!   and `extension`.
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

use std::{
	path::{Path, PathBuf},
	process::Command,
};

use bbtree::unsync::BBTreeMap;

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

	Roots:&BBTreeMap<String, String>,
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

/// Whether the named root package exists under `Out/node_modules`.
fn Root_Present(Out:&Path, Name:&str) -> bool {

	let Modules = Out.join("node_modules");

	let Path = match Name.split_once('/') {
		Some((Scope, Package)) => Modules.join(Scope).join(Package),

		None => Modules.join(Name),
	};

	Path.is_dir()
}

/// Returns the recorded installed count when `Out` already matches the desired
/// package.json, manifest role/editor/roots, root packages and (for
/// `development`) generated stubs/tsconfig.
fn Up_To_Date(
	Out:&Path,

	OutPackage:&serde_json::Value,

	Role:&str,

	EditorAbs:&Path,

	Roots:&BBTreeMap<String, String>,

	Types:&[String],
) -> Option<usize> {

	if &{
		let Eliminated:serde_json::Value =
			JSON::Parse::Fn(&File::Read::Fn(&Out.join("package.json")).ok()?)
				.ok()?;

		Eliminated
	} != OutPackage
	{
		return None;
	}

	let Manifest:serde_json::Value =
		JSON::Parse::Fn(&File::Read::Fn(&Out.join("Manifest.json")).ok()?)
			.ok()?;

	if Manifest["role"].as_str()? != Role {
		return None;
	}

	if Manifest["editor"].as_str()? != EditorAbs.to_string_lossy().as_ref() {
		return None;
	}

	if Manifest["roots"] != serde_json::to_value(Roots).ok()? {
		return None;
	}

	if Roots.keys().any(|Name| !Root_Present(Out, Name)) {
		return None;
	}

	if Role == "development" {
		if File::Read::Fn(&Out.join("Stubs.d.ts")).ok()? != Stubs() {
			return None;
		}

		if {
			let Eliminated:serde_json::Value = JSON::Parse::Fn(
				&File::Read::Fn(&Out.join("tsconfig.json")).ok()?,
			)
			.ok()?;

			Eliminated
		} != Development_Tsconfig(EditorAbs, Types)

		{
			return None;
		}
	}

	Manifest["installed"].as_u64().map(|Count| Count as usize)
}

/// Resolves the `pnpm` program: a bare name on POSIX, and on Windows the first
/// `pnpm<ext>` on `PATH` for the `PATHEXT` suffixes (a `.cmd` shim is not
/// found from the bare name). Falls back to the bare name.
fn Pnpm_Program() -> std::ffi::OsString {

	#[cfg(windows)]
	{
		if let Some(Path) = std::env::var_os("PATH") {
			let Raw = std::env::var("PATHEXT")
				.unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string());

			let mut Suffixes:Vec<String> = Raw
				.split(';')
				.map(|Each| Each.trim())
				.filter(|Each| !Each.is_empty())
				.map(|Each| {
					if Each.starts_with('.') {
						Each.to_string()
					} else {
						format!(".{Each}")
					}
				})
				.collect();

			if Suffixes.is_empty() {
				Suffixes = [".COM", ".EXE", ".BAT", ".CMD"]
					.iter()
					.map(|Each| (*Each).to_string())
					.collect();
			}

			for Directory in std::env::split_paths(&Path) {
				if Directory.as_os_str().is_empty() {
					continue;
				}

				for Suffix in &Suffixes {
					let Candidate = Directory.join(format!("pnpm{Suffix}"));

					if Candidate.is_file() {
						return Candidate.into_os_string();
					}
				}
			}
		}
	}

	std::ffi::OsString::from("pnpm")
}

/// Removes a Windows verbatim `\\?\` prefix so the generated `tsconfig.json`
/// and `Manifest.json` carry plain absolute paths that TypeScript and pnpm
/// accept. On other hosts the path is unchanged.
fn Simplify(Path:PathBuf) -> PathBuf {

	#[cfg(windows)]
	{
		let Text = Path.to_string_lossy();

		if let Some(Rest) = Text.strip_prefix(r"\\?\UNC\") {
			return PathBuf::from(format!(r"\\{}", Rest));
		}

		if let Some(Rest) = Text.strip_prefix(r"\\?\") {
			return PathBuf::from(Rest.to_string());
		}
	}

	Path
}

/// Wipes `Out`, provisions `Role` there with pnpm, returns installed count.
pub fn Fn(Editor:&Path, Out:&Path, Role:&str) -> Result<usize, String> {

	if !Roles.contains(&Role) {
		return Err("Role_Unknown".into());
	}

	let Text = File::Read::Fn(&Editor.join("package.json"))
		.map_err(|_| "Package_Missing".to_string())?;

	let Package:serde_json::Value = JSON::Parse::Fn(&Text)?;

	let Object = |Key:&str| -> BBTreeMap<String, String> {
		Tabular::JSON::String_Map(&Package, Key)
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

	let EditorAbs = Simplify(File::Canonical::Fn(Editor));

	let OutPackage = serde_json::json!({
		"dependencies": if Role == "development" { serde_json::json!({}) } else { serde_json::to_value(&Roots).unwrap_or_default() },
		"devDependencies": if Role == "development" { serde_json::to_value(&Roots).unwrap_or_default() } else { serde_json::json!({}) },
		"name": format!("water-environment-{}", Role),
		"private": true,
		"version": "1.0.0"
	});

	if let Some(Installed) =
		Up_To_Date(Out, &OutPackage, Role, &EditorAbs, &Roots, &Types)

	{
		return Ok(Installed);
	}

	// Ephemeral: always start from an empty directory when rebuilding.
	File::Clear::Fn(Out)?;

	JSON::Write::Fn(&Out.join("package.json"), &OutPackage)?;

	let mut Installed = 0usize;

	if !Roots.is_empty() {
		if !Command::new(Pnpm_Program())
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
		File::Write::Fn(&Out.join("Stubs.d.ts"), Stubs())?;

		JSON::Write::Fn(
			&Out.join("tsconfig.json"),

			&Development_Tsconfig(&EditorAbs, &Types),
		)?;
	}

	JSON::Write::Fn(
		&Out.join("Manifest.json"),

		&Manifest(&EditorAbs, Role, Installed, &Roots),
	)?;

	Ok(Installed)
}

#[cfg(test)]
mod Tests {
	use std::sync::atomic::{AtomicUsize, Ordering};

	use super::*;

	/// Unique suffix for scratch directories within this test binary.
	static Counter:AtomicUsize = AtomicUsize::new(0);

	/// Creates a fresh scratch directory under the system temp directory.
	fn Scratch(Name:&str) -> std::path::PathBuf {
		let Dir = std::env::temp_dir().join(format!(
			"Environment-{}-{}-{}",

			std::process::id(),

			Name,

			Counter.fetch_add(1, Ordering::SeqCst)
		));

		let _ = std::fs::remove_dir_all(&Dir);

		File::Ensure::Fn(&Dir).unwrap();

		Dir
	}

	/// Checks that an unsupported role returns `Role_Unknown`.
	#[test]
	fn Role_Unknown() {
		let Root = Scratch("role");

		assert_eq!(
			Fn(&Root, &Root.join("Out"), "unknown"),

			Err("Role_Unknown".into())
		);

		let _ = std::fs::remove_dir_all(&Root);
	}

	/// Checks that a missing `package.json` returns `Package_Missing`.
	#[test]
	fn Package_Missing() {
		let Root = Scratch("package");

		assert_eq!(
			Fn(&Root, &Root.join("Out"), "development"),

			Err("Package_Missing".into())
		);

		let _ = std::fs::remove_dir_all(&Root);
	}

	/// Checks the `extension` manifest fields and absence of `tsconfig.json`.
	#[test]
	fn Extension_Manifest_Records_Roles_And_Roots() {
		let Root = Scratch("extension");

		let Editor = Root.join("Editor");

		File::Ensure::Fn(&Editor).unwrap();

		JSON::Write::Fn(
			&Editor.join("package.json"),

			&serde_json::json!({ "dependencies": { "minimist": "^1.2.8" } }),
		)
		.unwrap();

		let Out = Root.join("Out");

		assert_eq!(Fn(&Editor, &Out, "extension"), Ok(0));

		let Manifest:serde_json::Value =
			JSON::Read::Fn(&Out.join("Manifest.json")).unwrap();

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

	/// Checks the generated `development` tsconfig and `Stubs.d.ts` contents.
	#[test]
	fn Development_Tsconfig_Contract() {
		let Root = Scratch("tsconfig");

		let Editor = Root.join("Editor");

		File::Ensure::Fn(&Editor.join("src")).unwrap();

		let EditorAbs = File::Canonical::Fn(&Editor);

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

		assert!(Config["exclude"].as_array().unwrap().iter().any(|Each| {
			Each.as_str().is_some_and(|Text| Text.contains("test"))
		}));

		assert!(
			Config["include"]
				.as_array()
				.unwrap()
				.iter()
				.any(|Each| Each.as_str() == Some("Stubs.d.ts"))
		);

		assert!(Stubs().contains("declare module \"electron\""));

		assert!(Stubs().contains("declare module \"original-fs\""));

		let _ = std::fs::remove_dir_all(&Root);
	}

	/// Checks that an up-to-date environment skips pnpm and preserves files.
	#[test]
	fn Up_To_Date_Production_Skips_Pnpm_And_Preserves_Files() {
		let Root = Scratch("uptodate");

		let Editor = Root.join("Editor");

		File::Ensure::Fn(&Editor).unwrap();

		JSON::Write::Fn(
			&Editor.join("package.json"),

			&serde_json::json!({ "dependencies": { "left-pad": "1.0.0" } }),
		)
		.unwrap();

		let EditorAbs = File::Canonical::Fn(&Editor);

		let Out = Root.join("Out");

		let Roots:BBTreeMap<String, String> =
			[("left-pad".to_string(), "1.0.0".to_string())]
				.into_iter()
				.collect();

		let Package = serde_json::json!({
			"dependencies": Roots,
			"devDependencies": {},
			"name": "water-environment-production",
			"private": true,
			"version": "1.0.0"
		});

		JSON::Write::Fn(&Out.join("package.json"), &Package).unwrap();

		JSON::Write::Fn(
			&Out.join("Manifest.json"),

			&Manifest(&EditorAbs, "production", 2, &Roots),
		)
		.unwrap();

		File::Ensure::Fn(&Out.join("node_modules/left-pad")).unwrap();

		File::Write::Fn(&Out.join("marker.txt"), "keep").unwrap();

		assert_eq!(Fn(&Editor, &Out, "production"), Ok(2));

		assert!(Out.join("marker.txt").is_file());

		assert_eq!(
			Up_To_Date(&Out, &Package, "production", &EditorAbs, &Roots, &[]),

			Some(2)
		);

		assert_eq!(
			Up_To_Date(
				&Out,

				&serde_json::json!({
					"dependencies": { "left-pad": "2.0.0" },
					"devDependencies": {},
					"name": "water-environment-production",
					"private": true,
					"version": "1.0.0"
				}),

				"production",

				&EditorAbs,

				&Roots,

				&[]
			),

			None
		);

		let _ = std::fs::remove_dir_all(&Root);
	}
}
