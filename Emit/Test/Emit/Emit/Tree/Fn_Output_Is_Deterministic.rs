//! # Emit::Test::Emit::Tree::Fn_Output_Is_Deterministic: Checks byte-identical output across independent and reordered runs
//!
//! ## Contract
//!
//! - Leaf `Emit::Tree::Fn_Output_Is_Deterministic` of `Emit::Test`; the parent
//!   router contract applies.

/// Checks byte-identical output across independent and reordered runs.
#[test]
fn Fn() {
	let A = "VSCodeAPI/window/showInformationMessage";

	let B = "VSCodeAPI/window/showWarningMessage";

	let (RootOne, MountainOne, WaterOne) = crate::Support::Fixture::Setup::Fn(
		&[
			crate::Support::Fixture::Row::Fn(B, "exact"),
			crate::Support::Fixture::Row::Fn(A, "exact"),
		],
		Some(&[A, B]),
	);

	let (RootTwo, MountainTwo, WaterTwo) = crate::Support::Fixture::Setup::Fn(
		&[
			crate::Support::Fixture::Row::Fn(A, "exact"),
			crate::Support::Fixture::Row::Fn(B, "exact"),
		],
		Some(&[A, B]),
	);

	assert_eq!(Emit::Emit::Fn(&MountainOne, &WaterOne).expect("emit one"), 6);

	assert_eq!(Emit::Emit::Fn(&MountainTwo, &WaterTwo).expect("emit two"), 6);

	let OutOne = crate::Support::Override::Generated::Fn(&MountainOne);

	let OutTwo = crate::Support::Override::Generated::Fn(&MountainTwo);

	let Names = [
		"Surfaces.rs".to_string(),
		"Contract.rs".to_string(),
		"Module.rs".to_string(),
		"Matrix.rs".to_string(),
		format!("{A}.rs"),
		format!("{B}.rs"),
	];

	for Name in Names.iter() {
		assert_eq!(
			std::fs::read_to_string(OutOne.join(Name)).expect("one"),
			std::fs::read_to_string(OutTwo.join(Name)).expect("two"),
			"nondeterministic output for {Name}"
		);
	}

	let SurfacesOne =
		std::fs::read_to_string(OutOne.join("Surfaces.rs")).expect("surfaces");

	let SurfacesFlat = crate::Support::Text::Squash::Fn(&SurfacesOne);

	assert!(
		SurfacesFlat
			.find(&crate::Support::Text::Squash::Fn(&format!(
				"Row{{Surface:\"{A}\""
			)))
			.expect("A row")
			< SurfacesFlat
				.find(&crate::Support::Text::Squash::Fn(&format!(
					"Row{{Surface:\"{B}\""
				)))
				.expect("B row"),
		"table must be sorted by Surface"
	);

	assert!(
		!OutOne.join(".Water_Emit.json").exists()
			&& !OutTwo.join(".Water_Emit.json").exists(),
		"typed emit state must not write a JSON manifest"
	);

	assert_eq!(
		crate::Support::State::Files(RootOne.path(), "Mountain"),
		crate::Support::State::Files(RootTwo.path(), "Mountain"),
		"nondeterministic emit state"
	);

	// Re-running with reordered rows in the same directory stays identical.
	let SurfacesBefore =
		std::fs::read_to_string(OutOne.join("Surfaces.rs")).expect("surfaces");

	let ModuleBefore =
		std::fs::read_to_string(OutOne.join("Module.rs")).expect("module");

	let MatrixBefore =
		std::fs::read_to_string(OutOne.join("Matrix.rs")).expect("matrix");

	crate::Support::Fixture::Write_Map::Fn(
		&WaterOne,
		&[
			crate::Support::Fixture::Row::Fn(A, "exact"),
			crate::Support::Fixture::Row::Fn(B, "exact"),
		],
	);

	Emit::Emit::Fn(&MountainOne, &WaterOne).expect("re-emit");

	assert_eq!(
		std::fs::read_to_string(OutOne.join("Surfaces.rs")).expect("surfaces"),
		SurfacesBefore
	);

	assert_eq!(
		std::fs::read_to_string(OutOne.join("Module.rs")).expect("module"),
		ModuleBefore
	);

	assert_eq!(
		std::fs::read_to_string(OutOne.join("Matrix.rs")).expect("matrix"),
		MatrixBefore
	);

	drop(RootOne);

	drop(RootTwo);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use Emit::Write;
