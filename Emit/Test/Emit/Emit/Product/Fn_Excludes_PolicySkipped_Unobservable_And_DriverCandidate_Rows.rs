//! # Emit::Test::Emit::Product::Fn_Excludes_PolicySkipped_Unobservable_And_DriverCandidate_Rows: Checks policy-skipped, unobservable, control and `DriverCandidate` rows are excluded from the product tree while `Produc
//!
//! ## Contract
//!
//! - Leaf `Emit::Product::Fn_Excludes_PolicySkipped_Unobservable_And_DriverCandidate_Rows` of `Emit::Test`; the parent router contract applies.

/// Checks policy-skipped, unobservable, control and `DriverCandidate` rows are
/// excluded from the product tree while `ProductTile` rows emit.
#[test]
fn Fn() {

	let Keep = "VSCodeAPI/window/showInformationMessage";

	let PolicySkipped = "VSCodeAPI/env/openExternal";

	let Unobservable = "ExtHostRPC/ExtHostChatAgentsShape2";

	let Driver = "VSCodeAPI/window/showWarningMessage";

	let Control = "CDP/switch";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[
			crate::Support::Fixture::Row::Fn(Keep, "exact"),

			crate::Support::Fixture::Row::Fn(PolicySkipped, "exact"),

			crate::Support::Fixture::Row::Fn(Unobservable, "exact"),

			crate::Support::Fixture::Row::Fn(Driver, "exact"),

			crate::Support::Fixture::Row::Fn(Control, "exact"),
		],

		Some(&[Keep, PolicySkipped, Unobservable, Driver, Control]),
	);

	crate::Support::Fixture::Write_RouteState_Rows::Fn(
		&WaterDir,

		&[
			(Keep, "ProductTile"),

			(PolicySkipped, "Observed"),

			(Unobservable, "Classified"),

			(Driver, "DriverCandidate"),

			(Control, "Classified"),
		],
	);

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
			"Row{{Surface:\"{Keep}\",Tile:\"Mountain/{Keep}\",Match:\"exact\",\
			 Provider:\"Passthrough\",State:\"ProductTile\""
		))),

		"{SurfacesText}"
	);

	for Excluded in [PolicySkipped, Unobservable, Driver, Control] {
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

	assert!(
		!Out.join("RPC.rs").exists(),

		"unobservable RPC row must not emit RPC.rs"
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
