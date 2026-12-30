//! # Environment::Environment::Development_Tsconfig: generated development tsconfig
//!
//! ## Contract
//!
//! - `Fn(EditorAbs:&Path, Types:&[String]) -> serde_json::Value`: the generated
//!   `tsconfig.json` for `development`: extends the Editor's
//!   `src/tsconfig.json`, pins canonical `rootDir`, resolves types from
//!   `./node_modules` and `./node_modules/@types`, excludes tests, and includes
//!   the `Stubs.d.ts` declarations.
//!
//! ## Limits
//!
//! - A pure JSON builder; it does not validate the Editor's tsconfig.

/// The generated `tsconfig.json` for `development`: extends the Editor's
/// `src/tsconfig.json`, pins canonical `rootDir`, resolves types from
/// `./node_modules` and `./node_modules/@types`, excludes tests, and includes
/// the `Stubs.d.ts` declarations.
pub(super) fn Fn(EditorAbs:&Path, Types:&[String]) -> serde_json::Value {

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

use std::path::Path;
