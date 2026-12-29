//! # Water::Test::CLI::Freeze::refuses_before_dispatch_without_writing: refuses_before_dispatch_without_writing
//!
//! ## Contract
//!
//! - Leaf `Freeze::refuses_before_dispatch_without_writing` of
//!   `Water::Test::CLI`; the parent router contract applies.

/// Frozen generation verbs are refused before dispatch and write no tree or
/// ledger directory.
#[tokio::test]
async fn Fn() {
	let Nonce = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Each| Each.as_nanos())
		.unwrap_or(0);

	let Root = std::env::temp_dir().join(format!(
		"water-freeze-{}-{Nonce}",
		std::process::id()
	));

	let Mountain = Root.join("Mountain");

	let WaterDir = Root.join("Water");

	let Editor = Root.join("Editor");

	let Cases = [
		Verb::Enum::Emit {
			Mountain:Mountain.clone(),

			WaterDir:WaterDir.clone(),

			Check:false,
		},

		Verb::Enum::Flow {
			Editor:Editor.clone(),

			WaterDir:WaterDir.clone(),

			MaxPasses:1,

			Live:false,
		},

		Verb::Enum::Harness {
			Editor:Editor.clone(),

			WaterDir:WaterDir.clone(),

			Port:9333,
		},
	];

	for Case in Cases {
		let Error = LibraryWater::CLI::Run::Fn(Some(Case))
			.await
			.expect_err("frozen generation verb must refuse before dispatch");

		assert!(
			Error.contains("frozen"),
			"error names the freeze: {Error}"
		);
	}

	assert!(
		!Root.exists(),
		"frozen verbs must not create any ledger or generated tree"
	);
}

use LibraryWater::CLI::Verb;
