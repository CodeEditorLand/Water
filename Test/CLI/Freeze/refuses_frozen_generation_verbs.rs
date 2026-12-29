//! # Water::Test::CLI::Freeze::refuses_frozen_generation_verbs: refuses_frozen_generation_verbs
//!
//! ## Contract
//!
//! - Leaf `Freeze::refuses_frozen_generation_verbs` of `Water::Test::CLI`; the
//!   parent router contract applies.

/// `Emit` without `--Check`, `Flow` and `Harness` are refused as frozen
/// generation.
#[test]
fn Fn() {
	let Cases = [
		Verb::Enum::Emit {
			Mountain:PathBuf::from("Mountain"),

			WaterDir:PathBuf::from("WaterDir"),

			Check:false,
		},

		Verb::Enum::Flow {
			Editor:PathBuf::from("Editor"),

			WaterDir:PathBuf::from("WaterDir"),

			MaxPasses:1,

			Live:false,
		},

		Verb::Enum::Harness {
			Editor:PathBuf::from("Editor"),

			WaterDir:PathBuf::from("WaterDir"),

			Port:9333,
		},
	];

	for Case in Cases {
		let Error = LibraryWater::CLI::Freeze::Check(&Case)
			.expect_err("frozen generation verb must be refused");

		assert!(
			Error.contains("frozen"),
			"error names the freeze: {Error}"
		);
	}
}

use std::path::PathBuf;

use LibraryWater::CLI::Verb;
