//! # Environment::Environment::Tests::Development_Tsconfig_Contract: development tsconfig
//!
//! ## Contract
//!
//! - Checks the generated `development` tsconfig and `Stubs.d.ts` contents.
//!
//! ## Limits
//!
//! - Offline path only; no pnpm install is run.

/// Checks the generated `development` tsconfig and `Stubs.d.ts` contents.
#[test]
fn Fn() {
	let Root = Scratch("tsconfig");

	let Editor = Root.join("Editor");

	File::Ensure::Fn(&Editor.join("src")).unwrap();

	let EditorAbs = File::Canonical::Fn(&Editor);

	let Config = Development_Tsconfig::Fn(&EditorAbs, &["node".to_string()]);

	let Expected = EditorAbs.join("src");

	assert_eq!(
		Config["extends"].as_str(),
		Some(Expected.join("tsconfig.json").to_string_lossy().as_ref())
	);

	assert_eq!(
		Config["compilerOptions"]["rootDir"].as_str(),
		Some(Expected.to_string_lossy().as_ref())
	);

	let TypeRoots = Config["compilerOptions"]["typeRoots"].as_array().unwrap();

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

	assert!(Stubs::Fn().contains("declare module \"electron\""));

	assert!(Stubs::Fn().contains("declare module \"original-fs\""));

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::File;

use super::Scratch::Fn as Scratch;

use super::super::{Development_Tsconfig, Support::Stubs};
