//! # Water::Test::CLI::Freeze::allows_read_only_emit_check_and_other_verbs: allows_read_only_emit_check_and_other_verbs
//!
//! ## Contract
//!
//! - Leaf `Freeze::allows_read_only_emit_check_and_other_verbs` of
//!   `Water::Test::CLI`; the parent router contract applies.

/// `Emit --Check` and non-generation verbs stay allowed by the freeze policy.
#[test]
fn Fn() {
	let Read_Only = Verb::Enum::Emit {
		Mountain:PathBuf::from("Mountain"),

		WaterDir:PathBuf::from("WaterDir"),

		Check:true,
	};

	LibraryWater::CLI::Freeze::Check(&Read_Only)
		.expect("Emit --Check stays allowed for the WaterEmitCheck gate");

	for Allowed in [
		Verb::Enum::Selfcheck { WaterDir:PathBuf::from("WaterDir") },

		Verb::Enum::Map { WaterDir:PathBuf::from("WaterDir") },
	] {
		LibraryWater::CLI::Freeze::Check(&Allowed)
			.expect("non-generation verb stays allowed");
	}
}

use std::path::PathBuf;

use LibraryWater::CLI::Verb;
