//! # Emit::Test::Emit::Refuse::Fn_Refuses_Missing_Dictionary: Checks `Dictionary_Missing` when no dictionary file exists
//!
//! ## Contract
//!
//! - Leaf `Emit::Refuse::Fn_Refuses_Missing_Dictionary` of `Emit::Test`; the
//!   parent router contract applies.

/// Checks `Dictionary_Missing` when no dictionary file exists.
#[test]
fn Fn() {

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(
			"VSCodeAPI/window/showInformationMessage",

			"exact",
		)],

		None,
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
