//! # Emit::Test::Emit::Product::Fn_Passes_Product_Boundary_With_All_ProductTile_Fixture: Checks an all-`ProductTile` fixture passes the gate and reports exact counts
//!
//! ## Contract
//!
//! - Leaf `Emit::Product::Fn_Passes_Product_Boundary_With_All_ProductTile_Fixture` of `Emit::Test`; the parent router contract applies.

/// Checks an all-`ProductTile` fixture passes the gate and reports exact
/// counts.
#[test]
fn Fn() {

	let A = "VSCodeAPI/window/showErrorMessage";

	let B = "VSCodeAPI/window/showWarningMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[
			crate::Support::Fixture::Row::Fn(A, "exact"),

			crate::Support::Fixture::Row::Fn(B, "exact"),
		],

		Some(&[A, B]),
	);

	let Report =
		Emit::Gate::Require::Fn(&WaterDir, &[A.to_string(), B.to_string()])
			.expect("gate must pass");

	assert_eq!(Report.Total, 2);

	assert_eq!(Report.Product, 2);

	assert_eq!(Report.Refused, 0);

	assert!(Report.Sample.is_empty());

	assert_eq!(Report.Ledger_Total, 2);

	assert_eq!(Report.Ledger_ProductTile, 2);

	assert_eq!(
		Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit"),

		6,

		"two surfaces + contract + module + matrix"
	);

	let Out = crate::Support::Override::Generated::Fn(&Mountain);

	assert!(Out.join("Surfaces.rs").is_file());

	assert!(Out.join(format!("{A}.rs")).is_file());

	assert!(Out.join(format!("{B}.rs")).is_file());

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
