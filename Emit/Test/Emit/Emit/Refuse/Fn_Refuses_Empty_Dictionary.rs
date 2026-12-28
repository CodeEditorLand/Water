//! # Emit::Test::Emit::Refuse::Fn_Refuses_Empty_Dictionary: Checks `Dictionary_Missing` when the dictionary has no surfaces
//!
//! ## Contract
//!
//! - Leaf `Emit::Refuse::Fn_Refuses_Empty_Dictionary` of `Emit::Test`; the
//!   parent router contract applies.

/// Checks `Dictionary_Missing` when the dictionary has no surfaces.
#[test]
fn Fn() {

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(
			"VSCodeAPI/window/showInformationMessage",

			"exact",
		)],

		Some(&[]),
	);

	assert_eq!(
		Emit::Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse"),

		"Dictionary_Missing"
	);

	assert!(!crate::Support::Override::Generated::Fn(&Mountain).exists());

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
