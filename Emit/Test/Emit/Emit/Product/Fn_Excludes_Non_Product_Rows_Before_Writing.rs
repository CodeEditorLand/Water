//! # Emit::Test::Emit::Product::Fn_Excludes_Non_Product_Rows_Before_Writing: Checks non-product rows are excluded before writing, so only `ProductTile` rows reach the generated tree
//!
//! ## Contract
//!
//! - Leaf `Emit::Product::Fn_Excludes_Non_Product_Rows_Before_Writing` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks non-product rows are excluded before writing, so only `ProductTile`
/// rows reach the generated tree.
#[test]
fn Fn() {

	let A = "VSCodeAPI/window/showErrorMessage";

	let B = "VSCodeAPI/window/showInformationMessage";

	let C = "VSCodeAPI/window/showWarningMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[
			crate::Support::Fixture::Row::Fn(A, "exact"),

			crate::Support::Fixture::Row::Fn(B, "exact"),

			crate::Support::Fixture::Row::Fn(C, "exact"),
		],

		Some(&[A, B, C]),
	);

	std::fs::write(
		WaterDir.join("RouteState.json"),

		serde_json::to_string_pretty(&serde_json::json!({
			"counts": { "ProductTile": 1, "total": 3 },
			"schema": "RouteState/0.0.1",
			"states": { "ProductTile": [A] },
			"surfaces": [
				{
					"Corroborated": true,
					"From": "Corroborated",
					"Gate": true,
					"Product": true,
					"State": "ProductTile",
					"Surface": A,
				},
				{
					"Corroborated": false,
					"From": "DriverCandidate",
					"Gate": false,
					"Product": false,
					"State": "Observed",
					"Surface": B,
				},
				{
					"Corroborated": false,
					"From": null,
					"Gate": false,
					"Product": false,
					"State": "DriverCandidate",
					"Surface": C,
				},
			],
		}))
		.expect("ledger json"),
	)
	.expect("write route state");

	assert_eq!(
		Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit product rows"),

		5,

		"one ProductTile surface + contract + module + matrix"
	);

	let Out = crate::Support::Override::Generated::Fn(&Mountain);

	let SurfacesText =
		std::fs::read_to_string(Out.join("Surfaces.rs")).expect("surfaces");

	let SurfacesFlat = crate::Support::Text::Squash::Fn(&SurfacesText);

	assert!(
		SurfacesFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Row{{Surface:\"{A}\""
		))),

		"{SurfacesText}"
	);

	for Excluded in [B, C] {
		assert!(
			!SurfacesFlat.contains(&crate::Support::Text::Squash::Fn(
				&format!("Row{{Surface:\"{Excluded}\"")
			)),

			"non-product row must be excluded: {SurfacesText}"
		);

		assert!(
			!Out.join(format!("{Excluded}.rs")).exists(),

			"non-product module {Excluded} must not be written"
		);
	}

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
