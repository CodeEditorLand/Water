//! # Environment::Environment::Tests::Up_To_Date_Production_Skips_Pnpm_And_Preserves_Files: up-to-date environment
//!
//! ## Contract
//!
//! - Checks that an up-to-date environment skips pnpm and preserves files.
//!
//! ## Limits
//!
//! - Offline path only; no pnpm install is run.

/// Checks that an up-to-date environment skips pnpm and preserves files.
#[test]
fn Fn() {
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
		&Manifest::Fn(&EditorAbs, "production", 2, &Roots),
	)
	.unwrap();

	File::Ensure::Fn(&Out.join("node_modules/left-pad")).unwrap();

	File::Write::Fn(&Out.join("marker.txt"), "keep").unwrap();

	assert_eq!(super::super::Fn(&Editor, &Out, "production"), Ok(2));

	assert!(Out.join("marker.txt").is_file());

	assert_eq!(
		Up_To_Date::Fn(&Out, &Package, "production", &EditorAbs, &Roots, &[]),
		Some(2)
	);

	assert_eq!(
		Up_To_Date::Fn(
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

use bbtree::unsync::BBTreeMap;
use Hosted::{File, JSON};

use super::Scratch::Fn as Scratch;

use super::super::{Manifest, Support::Up_To_Date};
