//! # Emit::Test::Emit::Product::Fn_Emits_ProductTile_State_For_Default_Rows: Checks default map rows emit `State: "ProductTile"` and authored overrides land in the separate override mirror with `St
//!
//! ## Contract
//!
//! - Leaf `Emit::Product::Fn_Emits_ProductTile_State_For_Default_Rows` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks default map rows emit `State: "ProductTile"` and authored overrides
/// land in the separate override mirror with `State: "Override"`.
#[test]
fn Fn() {

	let Default = "VSCodeAPI/window/showInformationMessage";

	let Overridden = "VSCodeAPI/window/showWarningMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[
			crate::Support::Fixture::Row::Fn(Default, "exact"),

			crate::Support::Fixture::Row::Fn(Overridden, "exact"),
		],

		Some(&[Default, Overridden]),
	);

	crate::Support::Override::Write_Overrides::Fn(
		&WaterDir,

		&format!(
			"pub const OVERRIDES:&[Row] = &[Row {{ Surface: \"{Overridden}\", \
			 Provider: \"Native\", State: \"Override\" }}];"
		),
	);

	Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit");

	let SurfacesText = std::fs::read_to_string(
		crate::Support::Override::Generated::Fn(&Mountain).join("Surfaces.rs"),
	)
	.expect("surfaces");

	let SurfacesFlat = crate::Support::Text::Squash::Fn(&SurfacesText);

	assert!(
		SurfacesFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Row{{Surface:\"{Default}\",Tile:\"Mountain/{Default}\",Match:\
			 \"exact\",Provider:\"Passthrough\",State:\"ProductTile\""
		))),

		"{SurfacesText}"
	);

	assert!(
		SurfacesFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Row{{Surface:\"{Overridden}\",Tile:\"Mountain/{Overridden}\",Match:\
			 \"exact\",Provider:\"Passthrough\",State:\"ProductTile\""
		))),

		"{SurfacesText}"
	);

	assert!(
		!SurfacesFlat.contains("State:\"Generated\""),

		"no row may carry the retired Generated state: {SurfacesText}"
	);

	let OverrideText = std::fs::read_to_string(
		Mountain
			.join("Configuration")
			.join("Override")
			.join("Water")
			.join("Surfaces.rs"),
	)
	.expect("override surfaces");

	assert!(
		crate::Support::Text::Squash::Fn(&OverrideText).contains(
			&crate::Support::Text::Squash::Fn(&format!(
				"Row{{Surface:\"{Overridden}\",Tile:\"Mountain/{Overridden}\",Match:\
			 \"exact\",Provider:\"Native\",State:\"Override\""
			))
		),

		"{OverrideText}"
	);

	assert!(
		!crate::Support::Text::Squash::Fn(&OverrideText).contains(
			&crate::Support::Text::Squash::Fn(&format!(
				"Surface:\"{Default}\""
			))
		),

		"an un-authored surface must not enter the override mirror: {OverrideText}"
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
