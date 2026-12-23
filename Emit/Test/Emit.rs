//! # Emit::Test::Emit: schema naming gate, row table, overrides, cleanup
//!
//! ## Contract
//!
//! - Fixture-based tests for the Emit generator: the naming gate refuses map
//!   and override rows whose candidate/surface is absent from `Dictionary.json`
//!   before writing; the emitted tree has one `Surfaces.rs` row table, one
//!   generic `Contract.rs` runtime, thin per-surface default modules and
//!   `Module.rs`/`Matrix.rs` indexes; authored `Overrides.rs` rows emit into
//!   the separate `Override/Water/Surfaces.rs` mirror by `Surface` and never
//!   rewrite generated rows; manifest-based cleanup removes stale generated
//!   files while preserving non-manifest files; output is deterministic across
//!   runs/orders.
//! - `MUST` fail on any emitted non-schema surface, missing table/per-surface
//!   artifact, stale file left behind, deleted manual file, or nondeterministic
//!   output (mechanism: `assert!`/`assert_eq!` panics).
//!
//! ## Limits
//!
//! - Runs against synthetic temporary fixtures and compiles the generated tree
//!   with the local `rustc`; it does not read a real Mountain tree.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};

/// Builds one map row JSON string for `Candidate` with match `Match`.
fn Row(Candidate:&str, Match:&str) -> String {
	format!(
		r#"{{
		"candidate": "{Candidate}",
		"match": "{Match}",
		"score": 1,
		"surface": "{Candidate}",
		"tile": "Mountain/{Candidate}"
	}}"#
	)
}

/// Writes `<WaterDir>/Map/Mountain.json` with the given row list and keeps the
/// fixture ledger in sync with those rows as `ProductTile`.
fn Write_Map(WaterDir:&Path, Rows:&[String]) {
	std::fs::write(
		WaterDir.join("Map/Mountain.json"),
		format!("{{\"files\":[{}],\"route\":\"Mountain\"}}", Rows.join(",")),
	)
	.expect("write map");

	Write_RouteState(WaterDir, &Row_Candidates(Rows));
}

/// Extracts the map `candidate` values from row JSON strings.
fn Row_Candidates(Rows:&[String]) -> Vec<String> {
	Rows.iter()
		.filter_map(|Row| serde_json::from_str::<serde_json::Value>(Row).ok())
		.filter_map(|Value| {
			Value
				.get("candidate")
				.and_then(|Item| Item.as_str())
				.map(str::to_string)
		})
		.collect()
}

/// Writes a minimal valid R2P2 `RouteState.json` whose listed surfaces are all
/// corroborated `ProductTile` rows; other states are empty.
fn Write_RouteState(WaterDir:&Path, Product:&[String]) {
	let mut Names = Product.to_vec();

	Names.sort();

	Names.dedup();

	let Count = Names.len();

	let Rows:Vec<serde_json::Value> = Names
		.iter()
		.map(|Surface| {
			serde_json::json!({
				"Classification": "Observed",
				"Corroborated": true,
				"Corroboration": {
					"Agree": true,
					"Independent": true,
					"Sources": ["Harness/Events.json", "Policy.json"],
					"Witness": "fixture witness",
				},
				"From": "Corroborated",
				"Gate": true,
				"Product": true,
				"State": "ProductTile",
				"Surface": Surface,
				"Witness": serde_json::Value::Null,
			})
		})
		.collect();

	std::fs::write(
		WaterDir.join("RouteState.json"),
		serde_json::to_string_pretty(&serde_json::json!({
			"counts": {
				"Classified": 0,
				"Corroborated": 0,
				"DriverCandidate": 0,
				"Gap": 0,
				"Observed": 0,
				"ProductTile": Count,
				"total": Count,
			},
			"demotions": [],
			"promotions": [],
			"schema": "RouteState/0.0.1",
			"states": {
				"Classified": [],
				"Corroborated": [],
				"DriverCandidate": [],
				"Gap": [],
				"Observed": [],
				"ProductTile": Names,
			},
			"surfaces": Rows,
		}))
		.expect("route state json"),
	)
	.expect("write route state");
}

/// Writes a valid R2P2 `RouteState.json` from `(Surface, State)` rows; only
/// `ProductTile` rows carry `Product`, `Corroborated` and `Gate` true.
fn Write_RouteState_Rows(WaterDir:&Path, Rows:&[(&str, &str)]) {
	let mut Sorted = Rows.to_vec();

	Sorted.sort_by(|Left, Right| Left.0.cmp(Right.0));

	let Surfaces:Vec<serde_json::Value> = Sorted
		.iter()
		.map(|(Surface, State)| {
			let Product = *State == "ProductTile";

			let Corroboration = if Product {
				serde_json::json!({
					"Agree": true,
					"Independent": true,
					"Sources": ["Harness/Events.json", "Policy.json"],
					"Witness": "fixture witness",
				})
			} else {
				serde_json::Value::Null
			};

			serde_json::json!({
				"Classification": "Observed",
				"Corroborated": Product,
				"Corroboration": Corroboration,
				"From": if Product { "Corroborated" } else { "DriverCandidate" },
				"Gate": Product,
				"Product": Product,
				"State": State,
				"Surface": Surface,
				"Witness": serde_json::Value::Null,
			})
		})
		.collect();

	let mut Product:Vec<String> = Sorted
		.iter()
		.filter(|(_, State)| *State == "ProductTile")
		.map(|(Surface, _)| (*Surface).to_string())
		.collect();

	Product.sort();

	Product.dedup();

	std::fs::write(
		WaterDir.join("RouteState.json"),
		serde_json::to_string_pretty(&serde_json::json!({
			"counts": {
				"Classified": 0,
				"Corroborated": 0,
				"DriverCandidate": 0,
				"Gap": 0,
				"Observed": 0,
				"ProductTile": Product.len(),
				"total": Surfaces.len(),
			},
			"demotions": [],
			"promotions": [],
			"schema": "RouteState/0.0.1",
			"states": {
				"Classified": [],
				"Corroborated": [],
				"DriverCandidate": [],
				"Gap": [],
				"Observed": [],
				"ProductTile": Product,
			},
			"surfaces": Surfaces,
		}))
		.expect("route state json"),
	)
	.expect("write route state");
}

/// Creates the temporary Mountain/Water layout and optional dictionary.
fn Setup(
	Rows:&[String],
	Dictionary:Option<&[&str]>,
) -> (TempDir, PathBuf, PathBuf) {
	let Root = tempfile::tempdir().expect("temp dir");

	let Mountain = Root.path().join("Element/Mountain");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(Mountain.join("Configuration/Source"))
		.expect("create Mountain");

	std::fs::create_dir_all(WaterDir.join("Map")).expect("create Map");

	Write_Map(&WaterDir, Rows);

	if let Some(Surfaces) = Dictionary {
		let List = Surfaces
			.iter()
			.map(|Item| format!("\"{Item}\""))
			.collect::<Vec<_>>()
			.join(",");

		std::fs::write(
			WaterDir.join("Dictionary.json"),
			format!("{{\"surfaces\":[{List}]}}"),
		)
		.expect("write dictionary");
	}

	let mut Product = Row_Candidates(Rows);

	if let Some(Surfaces) = Dictionary {
		for Surface in Surfaces {
			Product.push((*Surface).to_string());
		}
	}

	Write_RouteState(&WaterDir, &Product);

	(Root, Mountain, WaterDir)
}

/// The generated output directory under a temporary `Mountain` root.
fn Generated(Mountain:&Path) -> PathBuf {
	Mountain.join("Configuration").join("Generated").join("Water")
}

/// The authored override root under a temporary `Water` directory.
fn Override_Root(WaterDir:&Path) -> PathBuf {
	WaterDir.join("Override").join("Water")
}

/// Writes `Override/Water/Overrides.rs` with the given text.
fn Write_Overrides(WaterDir:&Path, Text:&str) {
	let Root = Override_Root(WaterDir);

	std::fs::create_dir_all(&Root).expect("create override root");

	std::fs::write(Root.join("Overrides.rs"), Text).expect("write overrides");
}

/// Writes `<WaterDir>/Shortcuts.json` with the given text.
fn Write_Shortcuts(WaterDir:&Path, Text:&str) {
	std::fs::write(WaterDir.join("Shortcuts.json"), Text)
		.expect("write shortcuts");
}

/// Writes `<WaterDir>/Protocol.json` with the given text.
fn Write_Protocol(WaterDir:&Path, Text:&str) {
	std::fs::write(WaterDir.join("Protocol.json"), Text)
		.expect("write protocol");
}

/// Removes all whitespace from `Text` for structural comparisons.
fn Squash(Text:&str) -> String {
	Text.chars().filter(|Each| !Each.is_whitespace()).collect()
}

/// Parses an emitted Rust file and panics with its name when it is invalid.
fn Parse(Name:&str, Text:&str) {
	syn::parse_file(Text).unwrap_or_else(|Error| {
		panic!("emitted {Name} does not parse: {Error}")
	});
}

/// Checks that a non-schema candidate is refused before any write.
#[test]
fn Fn_Refuses_Non_Schema_Surface_Before_Writing() {
	let (Root, Mountain, WaterDir) = Setup(
		&[Row("InventedSurface", "exact")],
		Some(&["VSCodeAPI/languages/registerHoverProvider"]),
	);

	let Error = Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(
		Error.contains("Non_Schema_Surface:InventedSurface"),
		"unexpected error: {Error}"
	);

	assert!(
		!Generated(&Mountain).exists(),
		"nothing must be written when the gate refuses"
	);

	drop(Root);
}

/// Checks that a non-schema map `surface` field is refused before writing.
#[test]
fn Fn_Refuses_Non_Schema_Declared_Surface() {
	let (Root, Mountain, WaterDir) = Setup(
		&[Row("VSCodeAPI/languages/registerHoverProvider", "exact")],
		Some(&["VSCodeAPI/languages/registerHoverProvider"]),
	);

	let MapPath = WaterDir.join("Map/Mountain.json");

	let Text = std::fs::read_to_string(&MapPath).expect("read map");

	std::fs::write(
		&MapPath,
		Text.replace(
			"\"surface\": \"VSCodeAPI/languages/registerHoverProvider\"",
			"\"surface\": \"BogusSurface\"",
		),
	)
	.expect("write map");

	let Error = Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(
		Error.contains("Non_Schema_Surface:BogusSurface"),
		"unexpected error: {Error}"
	);

	assert!(!Generated(&Mountain).exists());

	drop(Root);
}

/// Checks that a non-schema override row is refused before writing.
#[test]
fn Fn_Refuses_Non_Schema_Override_Row() {
	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(Surface, "exact")], Some(&[Surface]));

	Write_Overrides(
		&WaterDir,
		"pub const OVERRIDES:&[Row] = &[Row { Surface: \"BogusSurface\" }];",
	);

	let Error = Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(
		Error.contains("Non_Schema_Surface:BogusSurface"),
		"unexpected error: {Error}"
	);

	assert!(
		!Generated(&Mountain).exists(),
		"nothing must be written when an override row is refused"
	);

	drop(Root);
}

/// Checks that a non-string override field is refused as `Override_Invalid`.
#[test]
fn Fn_Refuses_Malformed_Overrides_Row() {
	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(Surface, "exact")], Some(&[Surface]));

	Write_Overrides(
		&WaterDir,
		"pub const OVERRIDES:&[Row] = &[Row { Surface: 42 }];",
	);

	let Error = Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(Error.contains("Override_Invalid:"), "unexpected error: {Error}");

	assert!(!Generated(&Mountain).exists());

	drop(Root);
}

/// Checks `Dictionary_Missing` when no dictionary file exists.
#[test]
fn Fn_Refuses_Missing_Dictionary() {
	let (Root, Mountain, WaterDir) =
		Setup(&[Row("VSCodeAPI/window/showInformationMessage", "exact")], None);

	assert_eq!(
		Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse"),
		"Dictionary_Missing"
	);

	assert!(!Generated(&Mountain).exists());

	drop(Root);
}

/// Checks `Dictionary_Missing` when the dictionary has no surfaces.
#[test]
fn Fn_Refuses_Empty_Dictionary() {
	let (Root, Mountain, WaterDir) = Setup(
		&[Row("VSCodeAPI/window/showInformationMessage", "exact")],
		Some(&[]),
	);

	assert_eq!(
		Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse"),
		"Dictionary_Missing"
	);

	assert!(!Generated(&Mountain).exists());

	drop(Root);
}

/// Checks the product gate refuses a missing `RouteState.json` before writing.
#[test]
fn Fn_Refuses_Missing_RouteState_Before_Writing() {
	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(Surface, "exact")], Some(&[Surface]));

	std::fs::remove_file(WaterDir.join("RouteState.json"))
		.expect("remove route state");

	let Error = Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(Error.contains("RouteState_Missing"), "unexpected error: {Error}");

	assert!(
		!Generated(&Mountain).exists(),
		"nothing must be written without a RouteState ledger"
	);

	drop(Root);
}

/// Checks the product gate refuses malformed and uncorroborated ledgers.
#[test]
fn Fn_Refuses_Invalid_RouteState_Before_Writing() {
	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(Surface, "exact")], Some(&[Surface]));

	std::fs::write(
		WaterDir.join("RouteState.json"),
		serde_json::to_string_pretty(&serde_json::json!({
			"counts": { "ProductTile": 1, "total": 1 },
			"schema": "RouteState/0.0.1",
			"states": { "ProductTile": [Surface] },
			"surfaces": [{
				"Corroborated": true,
				"From": "Corroborated",
				"Gate": false,
				"Product": true,
				"State": "ProductTile",
				"Surface": Surface,
			}],
		}))
		.expect("forged json"),
	)
	.expect("write forged route state");

	let Error = Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(
		Error.contains(
			"RouteState_Invalid:product_tile_requires_corroboration_and_gate:"
		),
		"unexpected error: {Error}"
	);

	assert!(!Generated(&Mountain).exists());

	std::fs::write(WaterDir.join("RouteState.json"), "{ not json")
		.expect("write malformed route state");

	let Error = Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(Error.contains("RouteState_Invalid:"), "unexpected error: {Error}");

	assert!(!Generated(&Mountain).exists());

	drop(Root);
}

/// Checks non-product rows are excluded before writing, so only `ProductTile`
/// rows reach the generated tree.
#[test]
fn Fn_Excludes_Non_Product_Rows_Before_Writing() {
	let A = "VSCodeAPI/window/showErrorMessage";

	let B = "VSCodeAPI/window/showInformationMessage";

	let C = "VSCodeAPI/window/showWarningMessage";

	let (Root, Mountain, WaterDir) = Setup(
		&[Row(A, "exact"), Row(B, "exact"), Row(C, "exact")],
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
		Emit::Fn(&Mountain, &WaterDir).expect("emit product rows"),
		5,
		"one ProductTile surface + contract + module + matrix"
	);

	let Out = Generated(&Mountain);

	let SurfacesText =
		std::fs::read_to_string(Out.join("Surfaces.rs")).expect("surfaces");

	let SurfacesFlat = Squash(&SurfacesText);

	assert!(
		SurfacesFlat.contains(&Squash(&format!("Row{{Surface:\"{A}\""))),
		"{SurfacesText}"
	);

	for Excluded in [B, C] {
		assert!(
			!SurfacesFlat
				.contains(&Squash(&format!("Row{{Surface:\"{Excluded}\""))),
			"non-product row must be excluded: {SurfacesText}"
		);

		assert!(
			!Out.join(format!("{Excluded}.rs")).exists(),
			"non-product module {Excluded} must not be written"
		);
	}

	drop(Root);
}

/// Checks an all-`ProductTile` fixture passes the gate and reports exact
/// counts.
#[test]
fn Fn_Passes_Product_Boundary_With_All_ProductTile_Fixture() {
	let A = "VSCodeAPI/window/showErrorMessage";

	let B = "VSCodeAPI/window/showWarningMessage";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(A, "exact"), Row(B, "exact")], Some(&[A, B]));

	let Report =
		::Emit::Gate::Require(&WaterDir, &[A.to_string(), B.to_string()])
			.expect("gate must pass");

	assert_eq!(Report.Total, 2);

	assert_eq!(Report.Product, 2);

	assert_eq!(Report.Refused, 0);

	assert!(Report.Sample.is_empty());

	assert_eq!(Report.Ledger_Total, 2);

	assert_eq!(Report.Ledger_ProductTile, 2);

	assert_eq!(
		Emit::Fn(&Mountain, &WaterDir).expect("emit"),
		6,
		"two surfaces + contract + module + matrix"
	);

	let Out = Generated(&Mountain);

	assert!(Out.join("Surfaces.rs").is_file());

	assert!(Out.join(format!("{A}.rs")).is_file());

	assert!(Out.join(format!("{B}.rs")).is_file());

	drop(Root);
}

/// Checks a non-product `SurfaceTable.json` row is excluded before writing,
/// so only `ProductTile` rows reach an explicitly written Element tree.
#[test]
fn Write_Element_Excludes_Non_Product_Surface_Before_Writing() {
	let Surface = "VSCodeAPI/languages/registerHoverProvider";

	let (Root, _Mountain, WaterDir) =
		Setup(&[Row(Surface, "exact")], Some(&[Surface]));

	let Wind = Root.path().join("Element/Wind");

	std::fs::create_dir_all(Wind.join("Configuration/Source"))
		.expect("create Wind");

	std::fs::write(WaterDir.join("SurfaceTable.json"), format!(
		r#"{{"surfaces":[{{"declared":true,"id":"{Surface}","kind":"callable","name":"registerHoverProvider","namespace":"VSCodeAPI/languages","observed":true,"surface":"{Surface}"}},{{"declared":false,"id":"workspace.save","kind":"field","name":"save","namespace":"workspace","observed":true,"surface":"workspace.save"}}]}}"#
	))
		.expect("write surface table");

	Write_RouteState(&WaterDir, &[Surface.to_string()]);

	assert_eq!(
		::Emit::SurfaceTree::Write_Element(&Wind, &WaterDir, "Wind")
			.expect("emit product rows"),
		3,
		"SurfaceTable, Module and override README"
	);

	let WindSurface = std::fs::read_to_string(
		Wind.join("Configuration/Generated/SurfaceTable.ts"),
	)
	.expect("read Wind surface table");

	assert!(
		WindSurface.contains(Surface),
		"ProductTile Wind row must be emitted: {WindSurface}"
	);

	assert!(
		!WindSurface.contains("workspace.save"),
		"non-product Wind row must be excluded: {WindSurface}"
	);

	drop(Root);
}

/// Checks policy-skipped, unobservable, control and `DriverCandidate` rows are
/// excluded from the product tree while `ProductTile` rows emit.
#[test]
fn Fn_Excludes_PolicySkipped_Unobservable_And_DriverCandidate_Rows() {
	let Keep = "VSCodeAPI/window/showInformationMessage";

	let PolicySkipped = "VSCodeAPI/env/openExternal";

	let Unobservable = "ExtHostRPC/ExtHostChatAgentsShape2";

	let Driver = "VSCodeAPI/window/showWarningMessage";

	let Control = "CDP/switch";

	let (Root, Mountain, WaterDir) = Setup(
		&[
			Row(Keep, "exact"),
			Row(PolicySkipped, "exact"),
			Row(Unobservable, "exact"),
			Row(Driver, "exact"),
			Row(Control, "exact"),
		],
		Some(&[Keep, PolicySkipped, Unobservable, Driver, Control]),
	);

	Write_RouteState_Rows(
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
		Emit::Fn(&Mountain, &WaterDir).expect("emit product rows"),
		5,
		"one ProductTile surface + contract + module + matrix"
	);

	let Out = Generated(&Mountain);

	let SurfacesText =
		std::fs::read_to_string(Out.join("Surfaces.rs")).expect("surfaces");

	let SurfacesFlat = Squash(&SurfacesText);

	assert!(
		SurfacesFlat.contains(&Squash(&format!(
			"Row{{Surface:\"{Keep}\",Tile:\"Mountain/{Keep}\",Match:\"exact\",\
			 Provider:\"Passthrough\",State:\"ProductTile\""
		))),
		"{SurfacesText}"
	);

	for Excluded in [PolicySkipped, Unobservable, Driver, Control] {
		assert!(
			!SurfacesFlat
				.contains(&Squash(&format!("Row{{Surface:\"{Excluded}\""))),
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

/// Checks default map rows emit `State: "ProductTile"` and authored overrides
/// land in the separate override mirror with `State: "Override"`.
#[test]
fn Fn_Emits_ProductTile_State_For_Default_Rows() {
	let Default = "VSCodeAPI/window/showInformationMessage";

	let Overridden = "VSCodeAPI/window/showWarningMessage";

	let (Root, Mountain, WaterDir) = Setup(
		&[Row(Default, "exact"), Row(Overridden, "exact")],
		Some(&[Default, Overridden]),
	);

	Write_Overrides(
		&WaterDir,
		&format!(
			"pub const OVERRIDES:&[Row] = &[Row {{ Surface: \"{Overridden}\", \
			 Provider: \"Native\", State: \"Override\" }}];"
		),
	);

	Emit::Fn(&Mountain, &WaterDir).expect("emit");

	let SurfacesText =
		std::fs::read_to_string(Generated(&Mountain).join("Surfaces.rs"))
			.expect("surfaces");

	let SurfacesFlat = Squash(&SurfacesText);

	assert!(
		SurfacesFlat.contains(&Squash(&format!(
			"Row{{Surface:\"{Default}\",Tile:\"Mountain/{Default}\",Match:\
			 \"exact\",Provider:\"Passthrough\",State:\"ProductTile\""
		))),
		"{SurfacesText}"
	);

	assert!(
		SurfacesFlat.contains(&Squash(&format!(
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
		Squash(&OverrideText).contains(&Squash(&format!(
			"Row{{Surface:\"{Overridden}\",Tile:\"Mountain/{Overridden}\",Match:\
			 \"exact\",Provider:\"Native\",State:\"Override\""
		))),
		"{OverrideText}"
	);

	assert!(
		!Squash(&OverrideText)
			.contains(&Squash(&format!("Surface:\"{Default}\""))),
		"an un-authored surface must not enter the override mirror: {OverrideText}"
	);

	drop(Root);
}

/// Checks the ledger is also accepted at `<WaterDir>/Target/RouteState.json`.
#[test]
fn Fn_Reads_RouteState_From_Target_Subdirectory() {
	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(Surface, "exact")], Some(&[Surface]));

	let Target = WaterDir.join("Target");

	std::fs::create_dir_all(&Target).expect("create Target");

	std::fs::rename(
		WaterDir.join("RouteState.json"),
		Target.join("RouteState.json"),
	)
	.expect("move route state");

	assert_eq!(Emit::Fn(&Mountain, &WaterDir).expect("emit"), 5);

	assert!(Generated(&Mountain).join("Surfaces.rs").is_file());

	drop(Root);
}

/// Checks the emitted files, row table, contract runtime and default module.
#[test]
fn Fn_Emits_Surfaces_Table_Contract_And_Per_Surface_Files() {
	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(Surface, "exact")], Some(&[Surface]));

	assert_eq!(
		Emit::Fn(&Mountain, &WaterDir).expect("emit"),
		5,
		"surfaces + contract + module + matrix + per-surface"
	);

	let Out = Generated(&Mountain);

	let SurfaceFile = format!("{Surface}.rs");

	for Name in [
		"Surfaces.rs",
		"Contract.rs",
		"Module.rs",
		"Matrix.rs",
		SurfaceFile.as_str(),
	] {
		let Path = Out.join(Name);

		assert!(Path.is_file(), "missing emitted {Name}");

		Parse(Name, &std::fs::read_to_string(&Path).expect("read"));
	}

	let SurfacesText =
		std::fs::read_to_string(Out.join("Surfaces.rs")).expect("surfaces");

	let SurfacesFlat = Squash(&SurfacesText);

	assert!(SurfacesFlat.contains("pubstructRow"), "{SurfacesText}");

	for Field in [
		"pubSurface:&'staticstr",
		"pubTile:&'staticstr",
		"pubMatch:&'staticstr",
		"pubProvider:&'staticstr",
		"pubState:&'staticstr",
	] {
		assert!(
			SurfacesFlat.contains(Field),
			"missing {Field}: {SurfacesText}"
		);
	}

	assert!(
		SurfacesFlat.contains("pubconstSURFACES:&[Row]=&["),
		"{SurfacesText}"
	);

	assert!(
		SurfacesFlat.contains(&Squash(&format!(
			"Row{{Surface:\"{Surface}\",Tile:\"Mountain/{Surface}\",Match:\"\
			 exact\",Provider:\"Passthrough\",State:\"ProductTile\""
		))),
		"{SurfacesText}"
	);

	let ContractText =
		std::fs::read_to_string(Out.join("Contract.rs")).expect("contract");

	let ContractFlat = Squash(&ContractText);

	assert!(ContractFlat.contains("pubtraitSurface"), "{ContractText}");

	assert!(ContractFlat.contains("constTILE:&'staticstr"), "{ContractText}");

	assert!(
		ContractFlat.contains("constSURFACE:&'staticstr"),
		"{ContractText}"
	);

	assert!(
		ContractFlat
			.contains("fnHandle(&self,Args:&str)->Result<String,String>"),
		"{ContractText}"
	);

	assert!(ContractFlat.contains("pubstructRegistry;"), "{ContractText}");

	assert!(
		ContractFlat.contains(
			"pubconstTABLE:&'\
			 static[super::Surfaces::Row]=super::Surfaces::SURFACES;"
		),
		"{ContractText}"
	);

	assert!(
		ContractFlat.contains("match(Row.Provider,Row.State)"),
		"{ContractText}"
	);

	assert!(
		ContractFlat.contains(
			"pubfnNative(Surface:&str,Args:&str)->Result<String,String>"
		),
		"{ContractText}"
	);

	assert!(ContractFlat.contains("super::Surfaces::NATIVE"), "{ContractText}");

	assert!(
		ContractFlat.contains("(\"Native\",_)=>Self::Native(Surface,Args)"),
		"{ContractText}"
	);

	assert!(
		ContractFlat
			.contains("(\"Relay\",_)=>Err(format!(\"Relay:{}\",Surface))"),
		"{ContractText}"
	);

	assert!(
		ContractFlat.contains("(\"Discard\",_)=>Ok(String::new())"),
		"{ContractText}"
	);

	assert!(
		ContractFlat.contains("Err(format!(\"Passthrough:{}\",Surface))"),
		"{ContractText}"
	);

	assert!(
		ContractFlat.contains("Err(format!(\"Unknown_Surface:{}\",Surface))"),
		"{ContractText}"
	);

	let Default =
		std::fs::read_to_string(Out.join(&SurfaceFile)).expect("default");

	let DefaultFlat = Squash(&Default);

	assert!(DefaultFlat.contains("usesuper::Contract::Surface;"), "{Default}");

	assert!(DefaultFlat.contains("pubconstTILE:&str"), "{Default}");

	assert!(DefaultFlat.contains("pubconstSURFACE:&str"), "{Default}");

	assert!(DefaultFlat.contains("pubconstMATCH:&str"), "{Default}");

	assert!(DefaultFlat.contains("pubstructDefault;"), "{Default}");

	assert!(DefaultFlat.contains("implSurfaceforDefault"), "{Default}");

	assert!(
		DefaultFlat.contains(&Squash(
			"Err(format!(\"Passthrough:{}\", self::SURFACE))"
		)),
		"{Default}"
	);

	let Module =
		std::fs::read_to_string(Out.join("Module.rs")).expect("module");

	assert!(
		Module.contains("//! # Generated::Module: the generated module index"),
		"{Module}"
	);

	assert!(Module.contains("// Generated by Water; do not edit."), "{Module}");

	assert!(!Module.contains("```"), "fence leaked into Module.rs: {Module}");

	let ModuleFlat = Squash(&Module);

	assert!(
		ModuleFlat.contains(&Squash("#[path = \"Contract.rs\"]")),
		"{Module}"
	);

	assert!(ModuleFlat.contains("pubmodContract;"), "{Module}");

	assert!(
		ModuleFlat.contains(&Squash("#[path = \"Surfaces.rs\"]")),
		"{Module}"
	);

	assert!(ModuleFlat.contains("pubmodSurfaces;"), "{Module}");

	assert!(
		ModuleFlat.contains(&Squash(&format!("#[path = \"{Surface}.rs\"]"))),
		"{Module}"
	);

	assert!(
		ModuleFlat.contains("pubmodVSCodeAPI_window_showInformationMessage;"),
		"{Module}"
	);

	let Matrix =
		std::fs::read_to_string(Out.join("Matrix.rs")).expect("matrix");

	let MatrixFlat = Squash(&Matrix);

	assert!(
		MatrixFlat.contains("pubconstTILE:&[(&str,&str,&str)]=&["),
		"{Matrix}"
	);

	assert!(
		MatrixFlat.contains(&Squash(&format!(
			"(\"Mountain/{Surface}\", \"{Surface}\", \"exact\",)"
		))),
		"{Matrix}"
	);

	drop(Root);
}

/// Checks override rows emit into the override mirror by `Surface`, stay
/// sorted, and never rewrite generated rows.
#[test]
fn Fn_Merges_Override_Rows_Into_Surfaces() {
	let First = "VSCodeAPI/window/showInformationMessage";

	let Second = "VSCodeAPI/window/showWarningMessage";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(First, "exact")], Some(&[First, Second]));

	Write_Overrides(
		&WaterDir,
		&format!(
			"use crate::Generated::Index::Surfaces::Row;\npub const OVERRIDES:&[Row] \
			 = &[\n\tRow {{ Surface: \"{First}\", Provider: \"Native\", \
			 State: \"Override\" }},\n\tRow {{ Surface: \"{Second}\", Tile: \
			 \"Mountain/{Second}\", Match: \"exact\", Provider: \"Discard\", \
			 State: \"Override\" }},\n];\n"
		),
	);

	assert_eq!(
		Emit::Fn(&Mountain, &WaterDir).expect("emit"),
		6,
		"one generated surface + contract + module + matrix + surfaces + \
		 override mirror"
	);

	let Out = Generated(&Mountain);

	assert!(Out.join(format!("{First}.rs")).is_file());

	assert!(
		!Out.join(format!("{Second}.rs")).exists(),
		"an override-only surface is not emitted as a generated module"
	);

	let SurfacesText =
		std::fs::read_to_string(Out.join("Surfaces.rs")).expect("surfaces");

	let SurfacesFlat = Squash(&SurfacesText);

	assert_eq!(
		SurfacesFlat.matches(&Squash(&format!("Surface:\"{First}\""))).count(),
		1,
		"generated row must appear once: {SurfacesText}"
	);

	assert!(
		SurfacesFlat.contains(&Squash(&format!(
			r#"Row{{Surface:"{First}",
			Tile:"Mountain/{First}",
			Match:"exact",
			Provider:"Passthrough",
			State:"ProductTile""#
		))),
		"{SurfacesText}"
	);

	assert!(
		!SurfacesFlat.contains(&Squash(&format!("Surface:\"{Second}\""))),
		"{SurfacesText}"
	);

	let OverrideOut =
		Mountain.join("Configuration").join("Override").join("Water");

	let OverrideText = std::fs::read_to_string(OverrideOut.join("Surfaces.rs"))
		.expect("override surfaces");

	let OverrideFlat = Squash(&OverrideText);

	assert!(
		OverrideFlat.contains(&Squash(&format!(
			r#"Row{{Surface:"{First}",
			Tile:"Mountain/{First}",
			Match:"exact",
			Provider:"Native",
			State:"Override""#
		))),
		"{OverrideText}"
	);

	assert!(
		OverrideFlat.contains(&Squash(&format!(
			"Row{{Surface:\"{Second}\",Tile:\"Mountain/{Second}\",Match:\"\
			 exact\",Provider:\"Discard\",State:\"Override\""
		))),
		"{OverrideText}"
	);

	assert!(
		OverrideFlat
			.find(&Squash(&format!("Row{{Surface:\"{First}\"")))
			.expect("first row")
			< OverrideFlat
				.find(&Squash(&format!("Row{{Surface:\"{Second}\"")))
				.expect("second row"),
		"override rows must be sorted by Surface"
	);

	assert!(
		!OverrideOut.join("Overrides.rs").exists(),
		"row source is input, not a copied override module"
	);

	assert!(
		OverrideOut.join("Module.rs").is_file(),
		"the override index is always emitted with the mirror"
	);

	assert!(
		std::fs::read_to_string(OverrideOut.join("Module.rs"))
			.expect("override module")
			.contains("pub mod Surfaces;"),
		"the override index declares the mirror"
	);

	drop(Root);
}

/// Checks manifest-driven stale cleanup and preservation of manual files.
#[test]
fn Fn_Manifest_Cleans_Stale_And_Keeps_Manual_Files() {
	let First = "VSCodeAPI/window/showInformationMessage";

	let Second = "VSCodeAPI/window/showWarningMessage";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(First, "exact")], Some(&[First, Second]));

	let Overlay = WaterDir.join("Generated").join("Water");

	std::fs::create_dir_all(&Overlay).expect("create overlay dir");

	std::fs::write(Overlay.join("Overlay.md"), "overlay")
		.expect("write overlay");

	assert_eq!(
		Emit::Fn(&Mountain, &WaterDir).expect("first emit"),
		6,
		"surfaces + contract + module + matrix + surface + overlay"
	);

	let Out = Generated(&Mountain);

	assert!(Out.join("Surfaces.rs").is_file());

	assert!(Out.join(format!("{First}.rs")).is_file());

	assert!(Out.join("Overlay.md").is_file());

	assert!(Out.join(".Water_Emit.json").is_file());

	std::fs::write(Out.join("Manual.rs"), "// manual fixture")
		.expect("write manual file");

	std::fs::remove_file(Overlay.join("Overlay.md")).expect("remove overlay");

	Write_Map(&WaterDir, &[Row(Second, "exact")]);

	assert_eq!(
		Emit::Fn(&Mountain, &WaterDir).expect("second emit"),
		5,
		"surfaces + contract + module + matrix + surface"
	);

	assert!(
		!Out.join(format!("{First}.rs")).exists(),
		"stale per-surface file must be deleted"
	);

	assert!(
		!Out.join("Overlay.md").exists(),
		"stale copied overlay must be deleted"
	);

	assert!(Out.join(format!("{Second}.rs")).is_file());

	assert!(
		Out.join("Manual.rs").is_file(),
		"non-manifest file must be preserved"
	);

	let Manifest = std::fs::read_to_string(Out.join(".Water_Emit.json"))
		.expect("read manifest");

	assert!(Manifest.contains("\"Surfaces.rs\""));

	assert!(Manifest.contains("\"Contract.rs\""));

	assert!(Manifest.contains(&format!("\"{Second}.rs\"")));

	assert!(!Manifest.contains(&format!("\"{First}.rs\"")));

	assert!(!Manifest.contains("\"Overlay.md\""));

	let Surfaces =
		std::fs::read_to_string(Out.join("Surfaces.rs")).expect("surfaces");

	assert!(Surfaces.contains(Second), "table must update to new surface");

	assert!(!Surfaces.contains(First), "old surface must leave the table");

	drop(Root);
}

/// Checks byte-identical output across independent and reordered runs.
#[test]
fn Fn_Output_Is_Deterministic() {
	let A = "VSCodeAPI/window/showInformationMessage";

	let B = "VSCodeAPI/window/showWarningMessage";

	let (RootOne, MountainOne, WaterOne) =
		Setup(&[Row(B, "exact"), Row(A, "exact")], Some(&[A, B]));

	let (RootTwo, MountainTwo, WaterTwo) =
		Setup(&[Row(A, "exact"), Row(B, "exact")], Some(&[A, B]));

	assert_eq!(Emit::Fn(&MountainOne, &WaterOne).expect("emit one"), 6);

	assert_eq!(Emit::Fn(&MountainTwo, &WaterTwo).expect("emit two"), 6);

	let OutOne = Generated(&MountainOne);

	let OutTwo = Generated(&MountainTwo);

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

	let SurfacesFlat = Squash(&SurfacesOne);

	assert!(
		SurfacesFlat
			.find(&Squash(&format!("Row{{Surface:\"{A}\"")))
			.expect("A row")
			< SurfacesFlat
				.find(&Squash(&format!("Row{{Surface:\"{B}\"")))
				.expect("B row"),
		"table must be sorted by Surface"
	);

	assert_eq!(
		std::fs::read_to_string(OutOne.join(".Water_Emit.json")).expect("m1"),
		std::fs::read_to_string(OutTwo.join(".Water_Emit.json")).expect("m2"),
		"nondeterministic manifest"
	);

	// Re-running with reordered rows in the same directory stays identical.
	let SurfacesBefore =
		std::fs::read_to_string(OutOne.join("Surfaces.rs")).expect("surfaces");

	let ModuleBefore =
		std::fs::read_to_string(OutOne.join("Module.rs")).expect("module");

	let MatrixBefore =
		std::fs::read_to_string(OutOne.join("Matrix.rs")).expect("matrix");

	Write_Map(&WaterOne, &[Row(A, "exact"), Row(B, "exact")]);

	Emit::Fn(&MountainOne, &WaterOne).expect("re-emit");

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

/// Checks that the emitted tree compiles with `rustc --edition 2024`.
#[test]
fn Fn_Generated_Tree_Compiles() {
	let A = "VSCodeAPI/window/showInformationMessage";

	let B = "VSCodeAPI/window/showWarningMessage";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(B, "exact"), Row(A, "exact")], Some(&[A, B]));

	std::fs::create_dir_all(&Override_Root(&WaterDir))
		.expect("create override root");

	Write_Overrides(
		&WaterDir,
		&format!(
			"pub const OVERRIDES:&[Row] = &[Row {{ Surface: \"{A}\", \
			 Provider: \"Native\", State: \"Override\" }}];"
		),
	);

	Emit::Fn(&Mountain, &WaterDir).expect("emit");

	let Out = Generated(&Mountain);

	let Rlib = Root.path().join("libGenerated.rlib");

	let Output = std::process::Command::new("rustc")
		.args([
			"--edition",
			"2024",
			"--crate-type",
			"lib",
			"--crate-name",
			"Generated",
		])
		.arg("-o")
		.arg(&Rlib)
		.arg(Out.join("Module.rs"))
		.output()
		.expect("run rustc");

	assert!(
		Output.status.success(),
		"generated tree must compile:\n{}",
		String::from_utf8_lossy(&Output.stderr)
	);

	drop(Root);
}

/// Checks the override README example, copied override module and row merge.
#[test]
fn Fn_Emits_Override_Readme_Example_And_Row_Merge() {
	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(Surface, "exact")], Some(&[Surface]));

	let OverrideRoot = Override_Root(&WaterDir);

	std::fs::create_dir_all(&OverrideRoot).expect("create override root");

	Write_Overrides(
		&WaterDir,
		&format!(
			"pub const OVERRIDES:&[Row] = &[Row {{ Surface: \"{Surface}\", \
			 Provider: \"Native\", State: \"Override\" }}];"
		),
	);

	let OverrideFile = OverrideRoot.join(format!("{Surface}.rs"));

	if let Some(Parent) = OverrideFile.parent() {
		std::fs::create_dir_all(Parent).expect("create override parent");
	}

	std::fs::write(
		&OverrideFile,
		format!(
			"pub const TILE:&str = \"Mountain/{Surface}\";\npub const \
			 SURFACE:&str = \"{Surface}\";\npub const MATCH:&str = \
			 \"exact\";\n"
		),
	)
	.expect("write override");

	assert_eq!(
		Emit::Fn(&Mountain, &WaterDir).expect("emit"),
		7,
		"surface + surfaces + contract + module + matrix + override copy + \
		 override mirror"
	);

	let Readme = OverrideRoot.join("README.md");

	assert!(Readme.is_file(), "override README must be emitted");

	let Text = std::fs::read_to_string(&Readme).expect("read readme");

	assert!(Text.contains("impl Surface for Override"), "{Text}");

	assert!(
		Text.contains("use crate::Generated::Index::Contract::Surface;"),
		"{Text}"
	);

	assert!(Text.contains("OVERRIDES"), "{Text}");

	assert!(Text.contains("Provider: \"Native\""), "{Text}");

	let OverrideOut =
		Mountain.join("Configuration").join("Override").join("Water");

	assert!(
		OverrideOut.join(format!("{Surface}.rs")).is_file(),
		"override file must be copied"
	);

	assert!(
		!OverrideOut.join("README.md").exists(),
		"README is docs, not a copied override"
	);

	assert!(
		!OverrideOut.join("Overrides.rs").exists(),
		"Overrides.rs is row input, not a copied override module"
	);

	let OverrideModule = std::fs::read_to_string(OverrideOut.join("Module.rs"))
		.expect("override module index");

	assert!(
		OverrideModule.contains("VSCodeAPI_window_showInformationMessage"),
		"{OverrideModule}"
	);

	let OverrideMatrix = std::fs::read_to_string(OverrideOut.join("Matrix.rs"))
		.expect("override matrix");

	assert!(
		Squash(&OverrideMatrix).contains(&Squash(&format!(
			"(\"Mountain/{Surface}\", \"{Surface}\", \"exact\",)"
		))),
		"{OverrideMatrix}"
	);

	let SurfacesText =
		std::fs::read_to_string(Generated(&Mountain).join("Surfaces.rs"))
			.expect("surfaces");

	assert!(
		Squash(&SurfacesText).contains(&Squash(&format!(
			"Row{{Surface:\"{Surface}\",Tile:\"Mountain/{Surface}\",Match:\"\
			 exact\",Provider:\"Passthrough\",State:\"ProductTile\""
		))),
		"{SurfacesText}"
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
		Squash(&OverrideText).contains(&Squash(&format!(
			"Row{{Surface:\"{Surface}\",Tile:\"Mountain/{Surface}\",Match:\"\
			 exact\",Provider:\"Native\",State:\"Override\""
		))),
		"{OverrideText}"
	);

	drop(Root);
}

/// Checks that `Shortcuts.json` promotes matching rows to `Native`, emits the
/// sorted `NATIVE` handler table, ignores non-matching surfaces and keeps the
/// generated tree compilable.
#[test]
fn Fn_Promotes_Shortcuts_To_Native_And_Emits_Native_Table() {
	let A = "VSCodeAPI/window/showInformationMessage";

	let B = "VSCodeAPI/window/showWarningMessage";

	let C = "VSCodeAPI/window/showErrorMessage";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(A, "exact"), Row(B, "exact")], Some(&[A, B, C]));

	Write_Shortcuts(
		&WaterDir,
		&format!(
			r#"{{
  "counts": {{ "entries": 2, "proposed": 2 }},
  "shortcuts": [
    {{
      "Entries": [
        {{ "Args": "[\"z\"]", "Result": "last" }},
        {{ "Args": "[\"a\"]", "Result": "first" }}
      ],
      "Kind": "pure",
      "Provider": "Native",
      "Surface": "{B}"
    }},
    {{
      "Entries": [
        {{ "Args": "[]", "Result": "null" }}
      ],
      "Kind": "handler",
      "Provider": "Native",
      "Surface": "{C}"
    }}
  ]
}}"#
		),
	);

	assert_eq!(
		Emit::Fn(&Mountain, &WaterDir).expect("emit"),
		6,
		"two surfaces + contract + module + matrix"
	);

	let Out = Generated(&Mountain);

	let SurfacesText =
		std::fs::read_to_string(Out.join("Surfaces.rs")).expect("surfaces");

	let SurfacesFlat = Squash(&SurfacesText);

	assert!(
		SurfacesFlat.contains(&Squash(&format!(
			"Row{{Surface:\"{A}\",Tile:\"Mountain/{A}\",Match:\"exact\",\
			 Provider:\"Passthrough\",State:\"ProductTile\""
		))),
		"{SurfacesText}"
	);

	assert!(
		SurfacesFlat.contains(&Squash(&format!(
			"Row{{Surface:\"{B}\",Tile:\"Mountain/{B}\",Match:\"exact\",\
			 Provider:\"Native\",State:\"ProductTile\""
		))),
		"{SurfacesText}"
	);

	assert!(SurfacesFlat.contains("pubstructHandler"), "{SurfacesText}");

	assert!(
		SurfacesFlat.contains("pubconstNATIVE:&[Handler]=&["),
		"{SurfacesText}"
	);

	assert!(
		SurfacesFlat.contains(&Squash(&format!(
			"Handler{{Surface:\"{B}\",Kind:\"pure\",Args:\"[\\\"a\\\"]\",\
			 Result:\"first\",}}"
		))),
		"{SurfacesText}"
	);

	assert!(
		SurfacesFlat.contains(&Squash(&format!(
			"Handler{{Surface:\"{B}\",Kind:\"pure\",Args:\"[\\\"z\\\"]\",\
			 Result:\"last\",}}"
		))),
		"{SurfacesText}"
	);

	assert!(
		SurfacesFlat
			.find(&Squash(&format!(
				"Handler{{Surface:\"{B}\",Kind:\"pure\",Args:\"[\\\"a\\\"]\""
			)))
			.expect("first handler")
			< SurfacesFlat
				.find(&Squash(&format!(
					"Handler{{Surface:\"{B}\",Kind:\"pure\",Args:\"[\\\"z\\\"]\""
				)))
				.expect("last handler"),
		"handler rows must sort by Args"
	);

	assert!(
		!SurfacesFlat.contains(&Squash(&format!("Row{{Surface:\"{C}\""))),
		"shortcut surface absent from the map must not add a row: \
		 {SurfacesText}"
	);

	assert!(
		!SurfacesFlat.contains(&Squash(&format!("Handler{{Surface:\"{C}\""))),
		"shortcut surface absent from the map must not add a handler: \
		 {SurfacesText}"
	);

	let Rlib = Root.path().join("libGenerated.rlib");

	let Output = std::process::Command::new("rustc")
		.args([
			"--edition",
			"2024",
			"--crate-type",
			"lib",
			"--crate-name",
			"Generated",
		])
		.arg("-o")
		.arg(&Rlib)
		.arg(Out.join("Module.rs"))
		.output()
		.expect("run rustc");

	assert!(
		Output.status.success(),
		"generated tree with Native handlers must compile:\n{}",
		String::from_utf8_lossy(&Output.stderr)
	);

	drop(Root);
}

/// Checks that shortcut promotion stays in the generated table while authored
/// overrides land in the override mirror, and an override without a `Provider`
/// inherits the shortcut `Native`.
#[test]
fn Fn_Override_Precedence_Wins_Over_Shortcuts() {
	let A = "VSCodeAPI/window/showInformationMessage";

	let B = "VSCodeAPI/window/showWarningMessage";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(A, "exact"), Row(B, "exact")], Some(&[A, B]));

	Write_Shortcuts(
		&WaterDir,
		&format!(
			r#"{{
  "counts": {{ "entries": 2, "proposed": 2 }},
  "shortcuts": [
    {{
      "Entries": [{{ "Args": "a", "Result": "r" }}],
      "Kind": "pure",
      "Provider": "Native",
      "Surface": "{A}"
    }},
    {{
      "Entries": [{{ "Args": "b", "Result": "s" }}],
      "Kind": "pure",
      "Provider": "Native",
      "Surface": "{B}"
    }}
  ]
}}"#
		),
	);

	Write_Overrides(
		&WaterDir,
		&format!(
			"pub const OVERRIDES:&[Row] = &[\nRow {{ Surface: \"{A}\", \
			 Provider: \"Discard\", State: \"Override\" }},\nRow {{ Surface: \
			 \"{B}\", State: \"Override\" }},\n];\n"
		),
	);

	Emit::Fn(&Mountain, &WaterDir).expect("emit");

	let SurfacesText =
		std::fs::read_to_string(Generated(&Mountain).join("Surfaces.rs"))
			.expect("surfaces");

	let SurfacesFlat = Squash(&SurfacesText);

	assert!(
		SurfacesFlat.contains(&Squash(&format!(
			"Row{{Surface:\"{A}\",Tile:\"Mountain/{A}\",Match:\"exact\",\
			 Provider:\"Native\",State:\"ProductTile\""
		))),
		"{SurfacesText}"
	);

	assert!(
		SurfacesFlat.contains(&Squash(&format!(
			"Row{{Surface:\"{B}\",Tile:\"Mountain/{B}\",Match:\"exact\",\
			 Provider:\"Native\",State:\"ProductTile\""
		))),
		"{SurfacesText}"
	);

	assert!(
		SurfacesFlat.contains(&Squash(&format!(
			"Handler{{Surface:\"{A}\",Kind:\"pure\",Args:\"a\",Result:\"r\",}}"
		))),
		"shortcut promotion keeps the Native handler: {SurfacesText}"
	);

	assert!(
		SurfacesFlat.contains(&Squash(&format!(
			"Handler{{Surface:\"{B}\",Kind:\"pure\",Args:\"b\",Result:\"s\",}}"
		))),
		"{SurfacesText}"
	);

	let OverrideText = std::fs::read_to_string(
		Mountain
			.join("Configuration")
			.join("Override")
			.join("Water")
			.join("Surfaces.rs"),
	)
	.expect("override surfaces");

	let OverrideFlat = Squash(&OverrideText);

	assert!(
		OverrideFlat.contains(&Squash(&format!(
			"Row{{Surface:\"{A}\",Tile:\"Mountain/{A}\",Match:\"exact\",\
			 Provider:\"Discard\",State:\"Override\""
		))),
		"{OverrideText}"
	);

	assert!(
		OverrideFlat.contains(&Squash(&format!(
			"Row{{Surface:\"{B}\",Tile:\"Mountain/{B}\",Match:\"exact\",\
			 Provider:\"Native\",State:\"Override\""
		))),
		"{OverrideText}"
	);

	drop(Root);
}

/// Checks that removing `Shortcuts.json` reverts rows to `Passthrough` and
/// clears the `NATIVE` table on the next emit.
#[test]
fn Fn_Removed_Shortcuts_Revert_Rows_To_Passthrough() {
	let A = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = Setup(&[Row(A, "exact")], Some(&[A]));

	Write_Shortcuts(
		&WaterDir,
		&format!(
			r#"{{
  "counts": {{ "entries": 1, "proposed": 1 }},
  "shortcuts": [
    {{
      "Entries": [{{ "Args": "a", "Result": "r" }}],
      "Kind": "pure",
      "Provider": "Native",
      "Surface": "{A}"
    }}
  ]
}}"#
		),
	);

	Emit::Fn(&Mountain, &WaterDir).expect("emit with shortcut");

	let Out = Generated(&Mountain);

	assert!(
		Squash(
			&std::fs::read_to_string(Out.join("Surfaces.rs"))
				.expect("surfaces")
		)
		.contains(&Squash(&format!(
			"Handler{{Surface:\"{A}\",Kind:\"pure\",Args:\"a\",Result:\"r\",}}"
		)))
	);

	std::fs::remove_file(WaterDir.join("Shortcuts.json"))
		.expect("remove shortcuts");

	Emit::Fn(&Mountain, &WaterDir).expect("emit without shortcut");

	let After =
		std::fs::read_to_string(Out.join("Surfaces.rs")).expect("surfaces");

	let AfterFlat = Squash(&After);

	assert!(
		AfterFlat.contains(&Squash(&format!(
			"Row{{Surface:\"{A}\",Tile:\"Mountain/{A}\",Match:\"exact\",\
			 Provider:\"Passthrough\",State:\"ProductTile\""
		))),
		"{After}"
	);

	assert!(
		!AfterFlat.contains(&Squash(&format!("Handler{{Surface:\"{A}\""))),
		"removed shortcut must clear Native handler rows: {After}"
	);

	assert!(AfterFlat.contains("pubconstNATIVE:&[Handler]=&[];"), "{After}");

	drop(Root);
}

/// Checks that malformed `Shortcuts.json` refuses before any write.
#[test]
fn Fn_Refuses_Malformed_Shortcuts_Before_Writing() {
	let A = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = Setup(&[Row(A, "exact")], Some(&[A]));

	Write_Shortcuts(&WaterDir, "{ not json");

	assert!(
		!Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse").is_empty()
	);

	assert!(
		!Generated(&Mountain).exists(),
		"nothing must be written when shortcuts are malformed"
	);

	drop(Root);
}

/// Extracts the 64-hex `DIGEST` literal from generated source.
fn Digest_Of(Text:&str) -> String { Named_Digest(Text, "DIGEST") }

/// Extracts a named 64-hex digest literal from generated source.
fn Named_Digest(Text:&str, Name:&str) -> String {
	let Flat = Squash(Text);

	let Marker = format!("pubconst{}:&str=\"", Name);

	let At = Flat
		.find(&Marker)
		.unwrap_or_else(|| panic!("missing digest {Name}: {Text}"));

	let Rest = &Flat[At + Marker.len()..];

	let Digest:String = Rest.chars().take_while(|Each| *Each != '"').collect();

	assert_eq!(
		Digest.len(),
		64,
		"{Name} digest must be 64 hex chars: {Digest}"
	);

	assert!(
		Digest.chars().all(|Each| Each.is_ascii_hexdigit()),
		"{Name} digest must be hex: {Digest}"
	);

	Digest
}

/// Checks Mountain's generated `RPC.rs` handler rows, sorting, digest, module
/// index and standalone compilation.
#[test]
fn Fn_Emits_Mountain_RPC_Handler_Rows() {
	let Main = "ExtHostRPC/MainThreadCommandsShape";

	let Host = "ExtHostRPC/ExtHostCommandsShape";

	let Interface = "ExtHostRPC/IExtHostEditorTabsShape";

	let API = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = Setup(
		&[
			Row(API, "exact"),
			Row(Main, "exact"),
			Row(Host, "exact"),
			Row(Interface, "exact"),
		],
		Some(&[API, Main, Host, Interface]),
	);

	assert_eq!(
		Emit::Fn(&Mountain, &WaterDir).expect("emit"),
		9,
		"4 surfaces + contract + module + matrix + rpc"
	);

	let Out = Generated(&Mountain);

	let RPCPath = Out.join("RPC.rs");

	assert!(RPCPath.is_file(), "RPC.rs must be emitted");

	let Text = std::fs::read_to_string(&RPCPath).expect("read rpc");

	Parse("RPC.rs", &Text);

	assert!(Text.contains("//! # Generated::RPC"), "{Text}");

	assert!(!Text.contains("```"), "fence leaked into RPC.rs: {Text}");

	let Flat = Squash(&Text);

	for Field in [
		"pubstructHandler",
		"pubSurface:&'staticstr",
		"pubShape:&'staticstr",
		"pubSide:&'staticstr",
		"pubconstDIGEST:&str",
		"pubconstCOUNT:usize",
		"pubconstHANDLERS:&[Handler]=&[",
		"pubfnFind(Surface:&str)->Option<&'staticHandler>",
		"pubfnKnown(Surface:&str)->bool",
	] {
		assert!(Flat.contains(Field), "missing {Field}: {Text}");
	}

	assert!(
		Flat.contains(&Squash(&format!(
			"Handler{{Surface:\"{Main}\",Shape:\"MainThreadCommandsShape\",\
			 Side:\"MainThread\",Tile:\"Mountain/{Main}\",Match:\"exact\",\
			 Provider:\"Passthrough\",State:\"ProductTile\",}}"
		))),
		"{Text}"
	);

	assert!(
		Flat.contains(&Squash(&format!(
			concat!(
				"Handler{{Surface:\"{Host}\",Shape:\"ExtHostCommandsShape\",",
				"Side:\"ExtHost\""
			),
			Host = Host
		))),
		"{Text}"
	);

	assert!(
		Flat.contains(&Squash(&format!(
			concat!(
				"Handler{{Surface:\"{Interface}\",Shape:\"IExtHostEditorTabsShape\",",
				"Side:\"ExtHost\""
			),
			Interface = Interface
		))),
		"{Text}"
	);

	assert!(
		!Flat.contains(&Squash(&format!("Handler{{Surface:\"{API}\""))),
		"non-RPC surface must not appear in RPC.rs: {Text}"
	);

	let HostAt = Flat
		.find(&Squash(&format!("Handler{{Surface:\"{Host}\"")))
		.expect("host row");

	let InterfaceAt = Flat
		.find(&Squash(&format!("Handler{{Surface:\"{Interface}\"")))
		.expect("interface row");

	assert!(
		HostAt < InterfaceAt
			&& InterfaceAt
				< Flat
					.find(&Squash(&format!("Handler{{Surface:\"{Main}\"")))
					.expect("main row"),
		"RPC rows must be sorted by Surface: {Text}"
	);

	let _Digest = Digest_Of(&Text);

	let Module =
		std::fs::read_to_string(Out.join("Module.rs")).expect("module");

	let ModuleFlat = Squash(&Module);

	assert!(ModuleFlat.contains(&Squash("#[path = \"RPC.rs\"]")), "{Module}");

	assert!(ModuleFlat.contains("pubmodRPC;"), "{Module}");

	let Rlib = Root.path().join("libGeneratedRPC.rlib");

	let Output = std::process::Command::new("rustc")
		.args([
			"--edition",
			"2024",
			"--crate-type",
			"lib",
			"--crate-name",
			"GeneratedRPC",
		])
		.arg("-o")
		.arg(&Rlib)
		.arg(Out.join("Module.rs"))
		.output()
		.expect("run rustc");

	assert!(
		Output.status.success(),
		"generated tree with RPC.rs must compile:\n{}",
		String::from_utf8_lossy(&Output.stderr)
	);

	drop(Root);
}

/// Checks RPC row determinism across runs and that override rows stay in the
/// override mirror instead of rewriting the generated RPC table.
#[test]
fn Fn_RPC_Rows_Are_Deterministic_And_Reflect_Overrides() {
	let Main = "ExtHostRPC/MainThreadCommandsShape";

	let Host = "ExtHostRPC/ExtHostCommandsShape";

	let (RootOne, MountainOne, WaterOne) =
		Setup(&[Row(Main, "exact"), Row(Host, "exact")], Some(&[Main, Host]));

	let (RootTwo, MountainTwo, WaterTwo) =
		Setup(&[Row(Host, "exact"), Row(Main, "exact")], Some(&[Main, Host]));

	assert_eq!(Emit::Fn(&MountainOne, &WaterOne).expect("emit one"), 7);

	assert_eq!(Emit::Fn(&MountainTwo, &WaterTwo).expect("emit two"), 7);

	let One = std::fs::read_to_string(Generated(&MountainOne).join("RPC.rs"))
		.expect("one rpc");

	assert_eq!(
		One,
		std::fs::read_to_string(Generated(&MountainTwo).join("RPC.rs"))
			.expect("two rpc"),
		"RPC.rs must be deterministic across row order"
	);

	let Before = Digest_Of(&One);

	Write_Overrides(
		&WaterOne,
		&format!(
			"pub const OVERRIDES:&[Row] = &[Row {{ Surface: \"{Main}\", \
			 Provider: \"Native\", State: \"Override\" }}];"
		),
	);

	Emit::Fn(&MountainOne, &WaterOne).expect("re-emit");

	let After = std::fs::read_to_string(Generated(&MountainOne).join("RPC.rs"))
		.expect("after rpc");

	assert_eq!(
		Before,
		Digest_Of(&After),
		"override change must not rewrite the generated RPC digest"
	);

	assert!(
		Squash(&After).contains(&Squash(&format!(
			"Handler{{Surface:\"{Main}\",Shape:\"MainThreadCommandsShape\",\
			 Side:\"MainThread\",Tile:\"Mountain/{Main}\",Match:\"exact\",\
			 Provider:\"Passthrough\",State:\"ProductTile\",}}"
		))),
		"{After}"
	);

	let OverrideText = std::fs::read_to_string(
		MountainOne
			.join("Configuration")
			.join("Override")
			.join("Water")
			.join("Surfaces.rs"),
	)
	.expect("override surfaces");

	assert!(
		Squash(&OverrideText).contains(&Squash(&format!(
			"Row{{Surface:\"{Main}\",Tile:\"Mountain/{Main}\",Match:\"exact\",\
			 Provider:\"Native\",State:\"Override\""
		))),
		"{OverrideText}"
	);

	drop(RootOne);

	drop(RootTwo);
}

/// Checks Mountain's RPC method and MainThread dispatch rows derive from
/// `Protocol.json` `shapeMethods` plus explicit method rows, keep the shape
/// digest unchanged, and emit sorted rows with independent digests.
#[test]
fn Fn_Emits_Mountain_RPC_Method_And_Dispatch_Rows_From_Protocol() {
	let Main = "ExtHostRPC/MainThreadCommandsShape";

	let Host = "ExtHostRPC/ExtHostCommandsShape";

	let Theming = "ExtHostRPC/MainThreadThemingShape";

	let API = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = Setup(
		&[
			Row(API, "exact"),
			Row(Main, "exact"),
			Row(Host, "exact"),
			Row(Theming, "exact"),
		],
		Some(&[API, Main, Host, Theming]),
	);

	Emit::Fn(&Mountain, &WaterDir).expect("emit without protocol");

	let Out = Generated(&Mountain);

	let BaseRPC =
		std::fs::read_to_string(Out.join("RPC.rs")).expect("base rpc");

	let BaseDigest = Digest_Of(&BaseRPC);

	let BaseFlat = Squash(&BaseRPC);

	assert!(
		BaseFlat.contains("pubconstMETHOD_COUNT:usize=0usize;"),
		"{BaseRPC}"
	);

	assert!(
		BaseFlat.contains("pubconstDISPATCH_COUNT:usize=0usize;"),
		"{BaseRPC}"
	);

	Write_Protocol(
		&WaterDir,
		r#"{
  "shapeMethods": {
    "ExtHostCommandsShape": ["$registerCommand", "$executeCommand"],
    "MainThreadCommandsShape": ["$registerCommand"],
    "MainThreadThemingShape": [],
    "UnrelatedShape": ["$ignored"]
  }
}"#,
	);

	assert_eq!(
		Emit::Fn(&Mountain, &WaterDir).expect("emit with protocol"),
		9,
		"4 surfaces + contract + module + matrix + rpc"
	);

	let Text = std::fs::read_to_string(Out.join("RPC.rs")).expect("read rpc");

	Parse("RPC.rs", &Text);

	assert_eq!(
		BaseDigest,
		Digest_Of(&Text),
		"shape Handler DIGEST must not change when methods arrive"
	);

	let Flat = Squash(&Text);

	for Field in [
		"pubstructMethod",
		"pubconstMETHOD_DIGEST:&str",
		"pubconstMETHOD_COUNT:usize",
		"pubconstMETHODS:&[Method]=&[",
		"pubfnFind_Method(Surface:&str)->Option<&'staticMethod>",
		"pubfnMethod_Known(Surface:&str)->bool",
		"pubstructDispatch",
		"pubconstDISPATCH_DIGEST:&str",
		"pubconstDISPATCH_COUNT:usize",
		"pubconstDISPATCH:&[Dispatch]=&[",
		"pubfnFind_Dispatch(Surface:&str)->Option<&'staticDispatch>",
		"pubfnDispatch_Method(Shape:&str,Method:&str)->Option<&'staticDispatch>",
		"pubstructGap",
		"pubconstGAP_DIGEST:&str",
		"pubconstGAP_COUNT:usize",
		"pubconstGAPS:&[Gap]=&[",
		"pubfnFind_Gap(Surface:&str)->Option<&'staticGap>",
		"pubfnGap_Shape(Shape:&str)->Option<&'staticGap>",
		"pubfnGap_Known(Surface:&str)->bool",
	] {
		assert!(Flat.contains(Field), "missing {Field}: {Text}");
	}

	assert!(
		Flat.contains(&Squash(
			"Method{Surface:\"ExtHostRPC/ExtHostCommandsShape/$executeCommand\",Shape:\"ExtHostCommandsShape\",Method:\"$executeCommand\",Side:\"ExtHost\",}"
		)),

		"{Text}"
	);

	assert!(
		Flat.contains(&Squash(
			"Method{Surface:\"ExtHostRPC/MainThreadCommandsShape/$registerCommand\",Shape:\"MainThreadCommandsShape\",Method:\"$registerCommand\",Side:\"MainThread\",}"
		)),

		"{Text}"
	);

	assert!(
		!Flat.contains(&Squash(
			"Method{Surface:\"ExtHostRPC/MainThreadThemingShape/$apply\""
		)),
		"zero-method shape must not get rows: {Text}"
	);

	assert!(
		!Flat.contains(&Squash("Shape:\"UnrelatedShape\"")),
		"unresolved shape methods must be ignored: {Text}"
	);

	assert!(
		Flat.contains(&Squash(
			"Dispatch{Surface:\"ExtHostRPC/MainThreadCommandsShape/$registerCommand\",Shape:\"MainThreadCommandsShape\",Method:\"$registerCommand\",}"
		)),

		"{Text}"
	);

	assert!(
		!Flat.contains(&Squash(
			"Dispatch{Surface:\"ExtHostRPC/ExtHostCommandsShape/$executeCommand\""
		)),
		"ExtHost methods must not enter the MainThread dispatch table: {Text}"
	);

	let ExecuteAt = Flat
		.find(&Squash(
			"Method{Surface:\"ExtHostRPC/ExtHostCommandsShape/$executeCommand\"",
		))
		.expect("execute row");

	let RegisterAt = Flat
		.find(&Squash(
			"Method{Surface:\"ExtHostRPC/ExtHostCommandsShape/$registerCommand\"",
		))
		.expect("register row");

	assert!(
		ExecuteAt < RegisterAt
			&& RegisterAt
				< Flat
					.find(&Squash(
						"Method{Surface:\"ExtHostRPC/MainThreadCommandsShape/$registerCommand\"",
					))
					.expect("main row"),
		"method rows must be sorted by Surface: {Text}"
	);

	assert_eq!(
		Named_Digest(&Text, "METHOD_DIGEST"),

		Hosted::Digest::Bytes_Fn([
		"ExtHostRPC/ExtHostCommandsShape/$executeCommand|ExtHostCommandsShape|$executeCommand|ExtHost",

		"ExtHostRPC/ExtHostCommandsShape/$registerCommand|ExtHostCommandsShape|$registerCommand|ExtHost",

		"ExtHostRPC/MainThreadCommandsShape/$registerCommand|MainThreadCommandsShape|$registerCommand|MainThread",
	]
	.join("\n").as_bytes()),

		"METHOD_DIGEST must cover every method row"
	);

	assert_eq!(
		Named_Digest(&Text, "DISPATCH_DIGEST"),

		Hosted::Digest::Bytes_Fn("ExtHostRPC/MainThreadCommandsShape/$registerCommand|MainThreadCommandsShape|$registerCommand".as_bytes()),

		"DISPATCH_DIGEST must cover every MainThread method row"
	);

	assert!(
		Flat.contains(&Squash(
			"Gap{Surface:\"ExtHostRPC/MainThreadThemingShape\",Shape:\"MainThreadThemingShape\",Reason:\"EmptyShapeMethods\",}"
		)),

		"zero-method MainThread shape must get an explicit gap row: {Text}"
	);

	assert!(
		!Flat.contains(&Squash(
			"Dispatch{Surface:\"ExtHostRPC/MainThreadThemingShape"
		)),
		"zero-method MainThread shape must not get dispatch rows: {Text}"
	);

	assert_eq!(
		Named_Digest(&Text, "GAP_DIGEST"),

		Hosted::Digest::Bytes_Fn("ExtHostRPC/MainThreadThemingShape|MainThreadThemingShape|EmptyShapeMethods".as_bytes()),

		"GAP_DIGEST must cover every explicit gap row"
	);

	let Rlib = Root.path().join("libGeneratedMethods.rlib");

	let Output = std::process::Command::new("rustc")
		.args([
			"--edition",
			"2024",
			"--crate-type",
			"lib",
			"--crate-name",
			"GeneratedMethods",
		])
		.arg("-o")
		.arg(&Rlib)
		.arg(Out.join("Module.rs"))
		.output()
		.expect("run rustc");

	assert!(
		Output.status.success(),
		"generated tree with RPC method/dispatch rows must compile:\n{}",
		String::from_utf8_lossy(&Output.stderr)
	);

	drop(Root);
}

/// Checks `Mountain_Source` derives explicit method and dispatch rows from
/// `ExtHostRPC/<Shape>/$<method>` input rows without a protocol map.
#[test]
fn RPC_Mountain_Source_Derives_Explicit_Method_And_Dispatch_Rows() {
	let Shape = "MainThreadThemingShape";

	let Shape_Surface = format!("ExtHostRPC/{Shape}");

	let Method = "$apply";

	let Method_Surface = format!("ExtHostRPC/{Shape}/{Method}");

	let Rows = vec![
		::Emit::RPC::Row {
			Surface:Shape_Surface.clone(),

			Shape:Shape.to_string(),

			Side:"MainThread".to_string(),

			Tile:format!("Mountain/{Shape_Surface}"),

			Match:"exact".to_string(),

			Provider:"Passthrough".to_string(),

			State:"Generated".to_string(),
		},
		::Emit::RPC::Row {
			Surface:Method_Surface.clone(),

			Shape:format!("{Shape}/{Method}"),

			Side:"MainThread".to_string(),

			Tile:format!("Mountain/{Method_Surface}"),

			Match:"exact".to_string(),

			Provider:"Passthrough".to_string(),

			State:"Generated".to_string(),
		},
	];

	let Text = ::Emit::RPC::Mountain_Source(&Rows).expect("mountain source");

	let Flat = Squash(&Text);

	assert!(
		Flat.contains(&Squash(&format!(
			"Method{{Surface:\"{Method_Surface}\",Shape:\"{Shape}\",Method:\"{Method}\",Side:\"MainThread\",}}"
		))),

		"{Text}"
	);

	assert!(
		Flat.contains(&Squash(&format!(
			"Dispatch{{Surface:\"{Method_Surface}\",Shape:\"{Shape}\",Method:\"{Method}\",}}"
		))),

		"{Text}"
	);

	assert_eq!(
		Text,
		::Emit::RPC::Mountain_Source(&Rows).expect("again"),
		"Mountain source must be deterministic"
	);
}

/// Checks method/dispatch output is deterministic across row and
/// `Protocol.json` order, and malformed protocol input refuses before writes.
#[test]
fn Fn_RPC_Method_Dispatch_Are_Deterministic_And_Refuse_Malformed_Protocol() {
	let Main = "ExtHostRPC/MainThreadCommandsShape";

	let Host = "ExtHostRPC/ExtHostCommandsShape";

	let (RootOne, MountainOne, WaterOne) =
		Setup(&[Row(Main, "exact"), Row(Host, "exact")], Some(&[Main, Host]));

	let (RootTwo, MountainTwo, WaterTwo) =
		Setup(&[Row(Host, "exact"), Row(Main, "exact")], Some(&[Main, Host]));

	Write_Protocol(
		&WaterOne,
		r#"{"shapeMethods":{"ExtHostCommandsShape":["$registerCommand","$executeCommand"],"MainThreadCommandsShape":["$registerCommand"]}}"#,
	);

	Write_Protocol(
		&WaterTwo,
		r#"{"shapeMethods":{"MainThreadCommandsShape":["$registerCommand"],"ExtHostCommandsShape":["$executeCommand","$registerCommand"]}}"#,
	);

	assert_eq!(Emit::Fn(&MountainOne, &WaterOne).expect("emit one"), 7);

	assert_eq!(Emit::Fn(&MountainTwo, &WaterTwo).expect("emit two"), 7);

	assert_eq!(
		std::fs::read_to_string(Generated(&MountainOne).join("RPC.rs"))
			.expect("one rpc"),
		std::fs::read_to_string(Generated(&MountainTwo).join("RPC.rs"))
			.expect("two rpc"),
		"RPC method/dispatch tables must be deterministic across input order"
	);

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(Main, "exact")], Some(&[Main]));

	Write_Protocol(&WaterDir, "{ not json");

	let Error = Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(Error.contains("Protocol_Invalid:"), "unexpected error: {Error}");

	assert!(
		!Generated(&Mountain).exists(),
		"nothing must be written when Protocol.json is malformed"
	);

	Write_Protocol(&WaterDir, r#"{"shapeMethods":[]}"#);

	let Error = Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(
		Error.contains("Protocol_Invalid:shapeMethods"),
		"unexpected error: {Error}"
	);

	assert!(!Generated(&Mountain).exists());

	drop(Root);

	drop(RootOne);

	drop(RootTwo);
}

/// Checks generated method/dispatch lookup functions compile and resolve by
/// exact surface and by MainThread shape/method pair.
#[test]
fn Fn_Emits_Mountain_RPC_Method_Dispatch_Lookups_Compile_And_Run() {
	let Main = "ExtHostRPC/MainThreadCommandsShape";

	let Host = "ExtHostRPC/ExtHostCommandsShape";

	let API = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = Setup(
		&[Row(API, "exact"), Row(Main, "exact"), Row(Host, "exact")],
		Some(&[API, Main, Host]),
	);

	Write_Protocol(
		&WaterDir,
		r#"{"shapeMethods":{"ExtHostCommandsShape":["$executeCommand"],"MainThreadCommandsShape":["$registerCommand"]}}"#,
	);

	Emit::Fn(&Mountain, &WaterDir).expect("emit");

	let SourcePath = Root.path().join("Lookup.rs");

	std::fs::write(&SourcePath, r#"
#[path = "Element/Mountain/Configuration/Generated/Water/Module.rs"]
mod Generated;

fn main() {
    use Generated::RPC::{
        DISPATCH_COUNT, Dispatch_Method, Find_Dispatch, Find_Method, METHOD_COUNT,
        Method_Known,
    };

    assert_eq!(METHOD_COUNT, 2);
    assert_eq!(DISPATCH_COUNT, 1);
    assert!(Method_Known("ExtHostRPC/MainThreadCommandsShape/$registerCommand"));
    assert!(Method_Known("ExtHostRPC/ExtHostCommandsShape/$executeCommand"));
    assert!(!Method_Known("ExtHostRPC/MainThreadCommandsShape/$missing"));
    let Method = Find_Method("ExtHostRPC/MainThreadCommandsShape/$registerCommand")
        .expect("method row");
    assert_eq!(Method.Shape, "MainThreadCommandsShape");
    assert_eq!(Method.Method, "$registerCommand");
    assert_eq!(Method.Side, "MainThread");
    let Dispatch = Find_Dispatch("ExtHostRPC/MainThreadCommandsShape/$registerCommand")
        .expect("dispatch row");
    assert_eq!(Dispatch.Shape, "MainThreadCommandsShape");
    assert_eq!(Dispatch.Method, "$registerCommand");
    let Same = Dispatch_Method("MainThreadCommandsShape", "$registerCommand")
        .expect("dispatch by pair");
    assert_eq!(Same.Surface, "ExtHostRPC/MainThreadCommandsShape/$registerCommand");
    assert!(Dispatch_Method("ExtHostCommandsShape", "$executeCommand").is_none());
    assert!(Find_Dispatch("ExtHostRPC/ExtHostCommandsShape/$executeCommand").is_none());
}
"#).expect("write lookup source");

	let Binary = Root.path().join("Lookup");

	let Output = std::process::Command::new("rustc")
		.args(["--edition", "2024", "--crate-name", "Lookup"])
		.arg("-o")
		.arg(&Binary)
		.arg(&SourcePath)
		.output()
		.expect("run rustc");

	assert!(
		Output.status.success(),
		"lookup harness must compile:\n{}",
		String::from_utf8_lossy(&Output.stderr)
	);

	let Run = std::process::Command::new(&Binary).output().expect("run lookup");

	assert!(
		Run.status.success(),
		"lookup harness must pass:\n{}",
		String::from_utf8_lossy(&Run.stderr)
	);

	drop(Root);
}

/// Checks the sibling Vine generated RPC tree is written from the same rows
/// and digest, is deterministic, and compiles standalone.
#[test]
fn Fn_Emits_Vine_RPC_Tree_From_Same_Rows() {
	let Main = "ExtHostRPC/MainThreadCommandsShape";

	let Host = "ExtHostRPC/ExtHostCommandsShape";

	let API = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = Setup(
		&[Row(API, "exact"), Row(Main, "exact"), Row(Host, "exact")],
		Some(&[API, Main, Host]),
	);

	let Vine = Root.path().join("Element").join("Vine");

	std::fs::create_dir_all(Vine.join("Configuration/Source"))
		.expect("create Vine");

	assert_eq!(
		Emit::Fn(&Mountain, &WaterDir).expect("emit"),
		11,
		"4 generated files + 3 surfaces + rpc + 3 vine files"
	);

	let VineOut = Vine.join("Configuration").join("Generated");

	let VineRPCPath = VineOut.join("RPC.rs");

	let VineModulePath = VineOut.join("Module.rs");

	assert!(VineRPCPath.is_file(), "Vine RPC.rs must be emitted");

	assert!(VineModulePath.is_file(), "Vine Module.rs must be emitted");

	let VineRPC = std::fs::read_to_string(&VineRPCPath).expect("read vine rpc");

	Parse("Vine/RPC.rs", &VineRPC);

	assert!(VineRPC.contains("//! # Vine::Generated::RPC"), "{VineRPC}");

	assert!(
		!VineRPC.contains("```"),
		"fence leaked into Vine RPC.rs: {VineRPC}"
	);

	let VineModule =
		std::fs::read_to_string(&VineModulePath).expect("read vine module");

	Parse("Vine/Module.rs", &VineModule);

	assert!(
		VineModule.contains("//! # Vine::Generated::Module"),
		"{VineModule}"
	);

	let ModuleFlat = Squash(&VineModule);

	assert!(
		ModuleFlat.contains(&Squash("#[path = \"RPC.rs\"]")),
		"{VineModule}"
	);

	assert!(ModuleFlat.contains("pubmodRPC;"), "{VineModule}");

	let MountainRPC =
		std::fs::read_to_string(Generated(&Mountain).join("RPC.rs"))
			.expect("read mountain rpc");

	assert_eq!(
		Digest_Of(&MountainRPC),
		Digest_Of(&VineRPC),
		"Vine and Mountain must share the RPC row digest"
	);

	let MountainFlat = Squash(&MountainRPC);

	let VineFlat = Squash(&VineRPC);

	for Surface in [Main, Host] {
		let Needle = Squash(&format!("Handler{{Surface:\"{Surface}\""));

		assert!(MountainFlat.contains(&Needle), "{MountainRPC}");

		assert!(VineFlat.contains(&Needle), "{VineRPC}");
	}

	assert!(
		!VineFlat.contains(&Squash(&format!("Handler{{Surface:\"{API}\""))),
		"Vine RPC.rs must carry only ExtHostRPC rows: {VineRPC}"
	);

	// Re-running with reordered rows stays byte-identical.
	Write_Map(
		&WaterDir,
		&[Row(Host, "exact"), Row(Main, "exact"), Row(API, "exact")],
	);

	Emit::Fn(&Mountain, &WaterDir).expect("re-emit");

	assert_eq!(
		std::fs::read_to_string(&VineRPCPath).expect("vine rpc again"),
		VineRPC,
		"Vine RPC.rs must be deterministic"
	);

	let Rlib = Root.path().join("libVineGenerated.rlib");

	let Output = std::process::Command::new("rustc")
		.args([
			"--edition",
			"2024",
			"--crate-type",
			"lib",
			"--crate-name",
			"VineGenerated",
		])
		.arg("-o")
		.arg(&Rlib)
		.arg(&VineModulePath)
		.output()
		.expect("run rustc");

	assert!(
		Output.status.success(),
		"generated Vine tree must compile:\n{}",
		String::from_utf8_lossy(&Output.stderr)
	);

	drop(Root);
}

/// Checks Vine's generated `Water.proto` carries one `ExtHostRPC` method per
/// `ExtHostRPC/<Shape>` row, sorted, deterministic, and valid proto3.
#[test]
fn Fn_Emits_Vine_Proto_From_RPC_Rows() {
	let Main = "ExtHostRPC/MainThreadCommandsShape";

	let Host = "ExtHostRPC/ExtHostCommandsShape";

	let Interface = "ExtHostRPC/IExtHostEditorTabsShape";

	let API = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = Setup(
		&[
			Row(API, "exact"),
			Row(Main, "exact"),
			Row(Host, "exact"),
			Row(Interface, "exact"),
		],
		Some(&[API, Main, Host, Interface]),
	);

	let Vine = Root.path().join("Element").join("Vine");

	std::fs::create_dir_all(Vine.join("Configuration/Source"))
		.expect("create Vine");

	Emit::Fn(&Mountain, &WaterDir).expect("emit");

	let VineOut = Vine.join("Configuration").join("Generated");

	let ProtoPath = VineOut.join("Water.proto");

	assert!(ProtoPath.is_file(), "Vine Water.proto must be emitted");

	let Proto = std::fs::read_to_string(&ProtoPath).expect("read vine proto");

	assert!(Proto.contains("syntax = \"proto3\";"), "{Proto}");

	assert!(Proto.contains("package Vine.Water;"), "{Proto}");

	assert!(Proto.contains("service ExtHostRPC {"), "{Proto}");

	assert!(Proto.contains("message RPCRequest {"), "{Proto}");

	assert!(Proto.contains("message RPCResponse {"), "{Proto}");

	assert!(!Proto.contains("```"), "fence leaked into Water.proto: {Proto}");

	assert!(
		!Proto.contains("showInformationMessage"),
		"non-RPC surface must not appear in Water.proto: {Proto}"
	);

	let VineRPC =
		std::fs::read_to_string(VineOut.join("RPC.rs")).expect("read vine rpc");

	let VineRPCFlat = Squash(&VineRPC);

	let mut Methods = [
		"ExtHostCommandsShape",
		"IExtHostEditorTabsShape",
		"MainThreadCommandsShape",
	];

	Methods.sort();

	let mut Last = 0usize;

	for Shape in Methods {
		let Needle = format!("rpc {Shape}(RPCRequest) returns (RPCResponse);");

		let At = Proto
			.find(&Needle)
			.unwrap_or_else(|| panic!("missing {Needle}: {Proto}"));

		assert!(At >= Last, "proto methods must be sorted by shape: {Proto}");

		Last = At;

		assert!(
			VineRPCFlat.contains(&Squash(&format!("Shape:\"{Shape}\""))),
			"handler row missing for {Shape}: {VineRPC}"
		);
	}

	// Re-running with reordered rows stays byte-identical.
	Write_Map(
		&WaterDir,
		&[
			Row(Host, "exact"),
			Row(Interface, "exact"),
			Row(Main, "exact"),
			Row(API, "exact"),
		],
	);

	Emit::Fn(&Mountain, &WaterDir).expect("re-emit");

	assert_eq!(
		std::fs::read_to_string(&ProtoPath).expect("proto again"),
		Proto,
		"Vine Water.proto must be deterministic"
	);

	// Validate with protoc when the local toolchain provides it.
	let Descriptor = Root.path().join("Water.desc");

	match std::process::Command::new("protoc")
		.args([
			"--descriptor_set_out",
			Descriptor.to_str().expect("descriptor path"),
			"--proto_path",
			VineOut.to_str().expect("vine out"),
		])
		.arg(&ProtoPath)
		.output()
	{
		Ok(Output) => {
			assert!(
				Output.status.success(),
				"generated Water.proto must compile:\n{}",
				String::from_utf8_lossy(&Output.stderr)
			);
		},

		Err(Error) if Error.kind() == std::io::ErrorKind::NotFound => {},

		Err(Error) => panic!("protoc failed to run: {Error}"),
	}

	drop(Root);
}

/// Checks Vine's generated `Water.proto` derives per-shape `$` methods from
/// `extHost.protocol.ts` and keeps zero-method shapes at shape level only.
#[test]
fn Fn_Emits_Vine_Proto_Shape_Methods_From_Protocol_Source() {
	let Main = "ExtHostRPC/MainThreadCommandsShape";

	let Host = "ExtHostRPC/ExtHostCommandsShape";

	let Theming = "ExtHostRPC/MainThreadThemingShape";

	let API = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = Setup(
		&[
			Row(API, "exact"),
			Row(Main, "exact"),
			Row(Host, "exact"),
			Row(Theming, "exact"),
		],
		Some(&[API, Main, Host, Theming]),
	);

	let Protocol = Root
		.path()
		.join("Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts");

	if let Some(Parent) = Protocol.parent() {
		std::fs::create_dir_all(Parent).expect("create protocol parent");
	}

	std::fs::write(
		&Protocol,
		r#"export interface ExtHostCommandsShape {
	$executeCommand(commandId: string, ...args: any[]): Promise<unknown>;
	$registerCommand(commandId: string): void;
}

export interface MainThreadCommandsShape {
	$registerCommand(id: string): void;
}

export interface MainThreadThemingShape {
}
"#,
	)
	.expect("write protocol source");

	let Vine = Root.path().join("Element").join("Vine");

	std::fs::create_dir_all(Vine.join("Configuration/Source"))
		.expect("create Vine");

	Emit::Fn(&Mountain, &WaterDir).expect("emit");

	let VineOut = Vine.join("Configuration").join("Generated");

	let ProtoPath = VineOut.join("Water.proto");

	let Proto = std::fs::read_to_string(&ProtoPath).expect("read proto");

	for Needle in [
		"rpc MainThreadCommandsShape(RPCRequest) returns (RPCResponse);",
		"rpc ExtHostCommandsShape(RPCRequest) returns (RPCResponse);",
		"rpc MainThreadThemingShape(RPCRequest) returns (RPCResponse);",
	] {
		assert!(Proto.contains(Needle), "missing {Needle}: {Proto}");
	}

	assert!(
		!Proto.lines().any(|Line| {
			Line.trim_start().starts_with("rpc ") && Line.contains("__")
		}),
		"per-method rpcs are pruned; proto stays shape-level only: {Proto}"
	);

	assert!(
		!Proto.contains("showInformationMessage"),
		"non-RPC surface must not appear in Water.proto: {Proto}"
	);

	assert!(
		Proto.find("rpc ExtHostCommandsShape(").expect("ext host shape")
			< Proto
				.find("rpc MainThreadCommandsShape(")
				.expect("main thread shape"),
		"shapes must be sorted: {Proto}"
	);

	// Re-running with reordered rows stays byte-identical.
	Write_Map(
		&WaterDir,
		&[
			Row(Theming, "exact"),
			Row(Host, "exact"),
			Row(Main, "exact"),
			Row(API, "exact"),
		],
	);

	Emit::Fn(&Mountain, &WaterDir).expect("re-emit");

	assert_eq!(
		std::fs::read_to_string(&ProtoPath).expect("proto again"),
		Proto,
		"Vine Water.proto with source methods must be deterministic"
	);

	drop(Root);
}

/// Checks explicit `ExtHostRPC/<Shape>/$method` rows add per-method proto
/// entries without the `$` prefix and without a source lookup.
#[test]
fn Fn_Emits_Vine_Proto_Explicit_Method_Rows() {
	let Shape = "ExtHostCommandsShape";

	let Method = "$doThing";

	let Rows = vec![
		::Emit::RPC::Row {
			Surface:format!("ExtHostRPC/{Shape}"),

			Shape:Shape.to_string(),

			Side:"ExtHost".to_string(),

			Tile:format!("Mountain/ExtHostRPC/{Shape}"),

			Match:"exact".to_string(),

			Provider:"Passthrough".to_string(),

			State:"Generated".to_string(),
		},
		::Emit::RPC::Row {
			Surface:format!("ExtHostRPC/{Shape}/{Method}"),

			Shape:format!("{Shape}/{Method}"),

			Side:"ExtHost".to_string(),

			Tile:format!("Mountain/ExtHostRPC/{Shape}/{Method}"),

			Match:"exact".to_string(),

			Provider:"Passthrough".to_string(),

			State:"Generated".to_string(),
		},
	];

	let Proto = ::Emit::Vine::Proto_Source(&Rows).expect("proto source");

	assert!(
		Proto.contains(&format!(
			"rpc {Shape}(RPCRequest) returns (RPCResponse);"
		)),
		"{Proto}"
	);

	assert!(
		!Proto.contains(&format!("rpc {Shape}__doThing(")),
		"per-method rpcs are pruned: {Proto}"
	);

	assert!(!Proto.contains("__$"), "{Proto}");

	assert!(
		!Proto.contains(&format!("rpc {Shape}/{Method}(")),
		"explicit method row must not become a bogus shape method: {Proto}"
	);
}

/// Checks the declared per-Element Generated/Override tree contract.
#[test]
fn Tree_Contract_Declares_Element_Trees() {
	assert_eq!(
		::Emit::Tree::Rows().len(),
		3,
		"Cocoon, Mountain and Vine tree contracts"
	);

	let Cocoon = ::Emit::Tree::For("Cocoon").expect("Cocoon contract");

	assert_eq!(Cocoon.Owner, "Water Emit");

	assert_eq!(Cocoon.Generated, "Configuration/Generated");

	assert_eq!(Cocoon.Override, "");

	assert_eq!(Cocoon.Features, "Water_Generated");

	let Mountain = ::Emit::Tree::For("Mountain").expect("Mountain contract");

	assert_eq!(Mountain.Owner, "Water Emit");

	assert_eq!(Mountain.Generated, "Configuration/Generated/Water");

	assert_eq!(Mountain.Override, "Configuration/Override/Water");

	assert!(Mountain.Features.contains("Water_Generated"));

	assert!(Mountain.Features.contains("Water_Override"));

	let Vine = ::Emit::Tree::For("Vine").expect("Vine contract");

	assert_eq!(Vine.Owner, "Water Emit");

	assert_eq!(Vine.Generated, "Configuration/Generated");

	assert_eq!(Vine.Override, "");

	assert_eq!(Vine.Features, "Water_Generated");

	assert!(::Emit::Tree::For("Sky").is_none());

	assert!(::Emit::Tree::For("Wind").is_none());

	for Element in ["Common", "Sky", "Worker"] {
		assert!(::Emit::Tree::For(Element).is_none());
	}

	assert!(::Emit::Tree::For("Missing").is_none());

	let Document = ::Emit::Tree::Document();

	for Needle in [
		"| Element | Owner | Generated | Override | Features |",
		"| Cocoon | Water Emit | `Configuration/Generated` | `-` | \
		 `Water_Generated` |",
		"| Mountain | Water Emit | `Configuration/Generated/Water` | \
		 `Configuration/Override/Water` | `Water_Generated, Water_Override` |",
		"| Vine | Water Emit | `Configuration/Generated` | `-` | \
		 `Water_Generated` |",
	] {
		assert!(Document.contains(Needle), "missing {Needle}: {Document}");
	}
}

/// Checks the explicit `SurfaceTree::Write_Element` generator emits a typed
/// surface tree and override scaffold from the shared `SurfaceTable.json` and
/// re-emits deterministically.
#[test]
fn Write_Element_Emits_Typed_Surface_Tree_From_SurfaceTable() {
	let Surface = "VSCodeAPI/languages/registerHoverProvider";

	let (Root, _Mountain, WaterDir) =
		Setup(&[Row(Surface, "exact")], Some(&[Surface]));

	let Wind = Root.path().join("Element/Wind");

	std::fs::create_dir_all(Wind.join("Configuration/Source"))
		.expect("create Wind");

	std::fs::write(WaterDir.join("SurfaceTable.json"), format!(
		r#"{{"surfaces":[{{"declared":true,"id":"{Surface}","kind":"callable","name":"registerHoverProvider","namespace":"VSCodeAPI/languages","observed":true,"surface":"{Surface}"}},{{"declared":false,"id":"workspace.save","kind":"field","name":"save","namespace":"workspace","observed":true,"surface":"workspace.save"}}]}}"#
	))
		.expect("write surface table");

	Write_RouteState(
		&WaterDir,
		&[Surface.to_string(), "workspace.save".to_string()],
	);

	let Count = ::Emit::SurfaceTree::Write_Element(&Wind, &WaterDir, "Wind")
		.expect("emit");

	assert_eq!(Count, 3, "SurfaceTable, Module and override README");

	let Out = Wind.join("Configuration/Generated");

	let SurfacePath = Out.join("SurfaceTable.ts");

	let ModulePath = Out.join("Module.ts");

	assert!(SurfacePath.is_file(), "Wind SurfaceTable.ts must be emitted");

	assert!(ModulePath.is_file(), "Wind Module.ts must be emitted");

	assert!(
		Wind.join("Configuration/Override/README.md").is_file(),
		"Wind override scaffold README must be emitted"
	);

	let SurfaceText =
		std::fs::read_to_string(&SurfacePath).expect("read surface");

	let ModuleText = std::fs::read_to_string(&ModulePath).expect("read module");

	assert!(
		SurfaceText.contains("// Generated by Water; do not edit."),
		"{SurfaceText}"
	);

	assert!(
		SurfaceText.contains("export type SurfaceID = SurfaceEntry[\"id\"];"),
		"{SurfaceText}"
	);

	assert!(
		SurfaceText.contains("export const SURFACE_IDS: readonly SurfaceID[]"),
		"{SurfaceText}"
	);

	assert!(
		SurfaceText.contains(
			"export const SURFACE_BY_ID: Readonly<Record<SurfaceID, SurfaceRow>>"
		),
		"{SurfaceText}"
	);

	assert!(
		SurfaceText.contains("export function FindSurface(ID: SurfaceID)"),
		"{SurfaceText}"
	);

	assert!(
		SurfaceText.contains(Surface),
		"surface ID must be emitted: {SurfaceText}"
	);

	assert!(
		SurfaceText.contains("workspace.save"),
		"second row must be emitted: {SurfaceText}"
	);

	assert!(
		ModuleText.contains("export * from \"./SurfaceTable.js\";"),
		"{ModuleText}"
	);

	::Emit::SurfaceTree::Write_Element(&Wind, &WaterDir, "Wind")
		.expect("re-emit");

	assert_eq!(
		std::fs::read_to_string(&SurfacePath).expect("read surface again"),
		SurfaceText,
		"Wind SurfaceTable.ts must be deterministic"
	);

	assert_eq!(
		std::fs::read_to_string(&ModulePath).expect("read module again"),
		ModuleText,
		"Wind Module.ts must be deterministic"
	);
}

/// Checks `Emit::Fn` emits no shared TypeScript surface tree:
/// `SurfaceTree::Elements()` is empty, so neither Wind nor other Elements
/// receive a generated `SurfaceTable.ts`/`Module.ts`, while Cocoon's typed
/// `MainContext.ts` still emits.
#[test]
fn Fn_Emits_No_Shared_Surface_Tree() {
	let Surface = "VSCodeAPI/languages/registerHoverProvider";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(Surface, "exact")], Some(&[Surface]));

	std::fs::write(WaterDir.join("SurfaceTable.json"), format!(
		r#"{{"surfaces":[{{"declared":true,"id":"{Surface}","kind":"callable","name":"registerHoverProvider","namespace":"VSCodeAPI/languages","observed":true,"surface":"{Surface}"}}]}}"#
	))
		.expect("write surface table");

	let Wind = Root.path().join("Element/Wind");

	std::fs::create_dir_all(Wind.join("Configuration/Source"))
		.expect("create Wind");

	let Others = ["Cocoon", "Common", "Sky", "Worker"];

	for Element in Others {
		std::fs::create_dir_all(
			Root.path().join("Element").join(Element).join("Source"),
		)
		.expect("create Element");
	}

	Write_Cocoon_Fixture(&WaterDir);

	Write_Cocoon_RouteState(
		&WaterDir,
		&[
			Surface.to_string(),
			"ExtHostRPC/MainThreadCommandsShape".to_string(),
			"ExtHostRPC/MainThreadLanguageModelToolsShape".to_string(),
			"ExtHostRPC/MainThreadThemingShape".to_string(),
		],
	);

	assert!(
		::Emit::SurfaceTree::Elements().is_empty(),
		"no Element consumes the shared SurfaceTree at HEAD"
	);

	Emit::Fn(&Mountain, &WaterDir).expect("emit");

	let WindGenerated = Wind.join("Configuration/Generated");

	assert!(
		!WindGenerated.join("SurfaceTable.ts").exists(),
		"Wind must not receive the shared SurfaceTable.ts"
	);

	assert!(
		!WindGenerated.join("Module.ts").exists(),
		"Wind must not receive the shared Module.ts"
	);

	let CocoonGenerated =
		Root.path().join("Element/Cocoon/Configuration/Generated");

	assert!(
		CocoonGenerated.join("MainContext.ts").is_file(),
		"Cocoon MainContext.ts must be emitted"
	);

	assert!(
		!CocoonGenerated.join("SurfaceTable.ts").exists(),
		"Cocoon must not receive the shared SurfaceTable.ts"
	);

	let Others:&[&str] = &["Common", "Sky", "Worker"];

	for Element in Others {
		let Generated = Root
			.path()
			.join("Element")
			.join(Element)
			.join("Configuration/Generated");

		assert!(
			!Generated.join("SurfaceTable.ts").exists(),
			"{Element} must not receive a duplicate SurfaceTable.ts"
		);

		assert!(
			!Generated.join("Module.ts").exists(),
			"{Element} must not receive a duplicate Module.ts"
		);
	}
}

/// Checks `SurfaceTree::Write_Element` refuses a malformed shared surface
/// table.
#[test]
fn Write_Element_Refuses_Malformed_Surface_Table() {
	let Surface = "VSCodeAPI/languages/registerHoverProvider";

	let (Root, _Mountain, WaterDir) =
		Setup(&[Row(Surface, "exact")], Some(&[Surface]));

	let Wind = Root.path().join("Element/Wind");

	std::fs::create_dir_all(Wind.join("Configuration/Source"))
		.expect("create Wind");

	std::fs::write(
		WaterDir.join("SurfaceTable.json"),

		r#"{"surfaces":[{"id":"x","surface":"x","kind":"weird","namespace":"n","name":"x","declared":true,"observed":true}]}"#,
	)
	.expect("write surface table");

	let Error = ::Emit::SurfaceTree::Write_Element(&Wind, &WaterDir, "Wind")
		.expect_err("must refuse");

	assert!(
		Error.contains("SurfaceTable_Invalid:kind:weird"),
		"unexpected error: {Error}"
	);

	assert!(
		!Wind.join("Configuration/Generated/SurfaceTable.ts").exists(),
		"must not emit a malformed table"
	);
}

/// Checks the explicit `SurfaceTree::Write_Element` tree carries the typed
/// policy, shortcut, UI and protocol tables from Water's ledger artifacts,
/// keeps `SurfaceTable.ts` byte-identical, exports every module and is
/// deterministic.
#[test]
fn Write_Element_Emits_Typed_Tables_From_Water_Ledgers() {
	let First = "VSCodeAPI/window/showInformationMessage";

	let Second = "VSCodeAPI/window/showWarningMessage";

	let (Root, _Mountain, WaterDir) = Setup(
		&[Row(First, "exact"), Row(Second, "exact")],
		Some(&[First, Second]),
	);

	let Wind = Root.path().join("Element/Wind");

	std::fs::create_dir_all(Wind.join("Configuration/Source"))
		.expect("create Wind");

	std::fs::write(WaterDir.join("SurfaceTable.json"), &format!(
		r#"{{"surfaces":[{{"declared":true,"id":"{First}","kind":"callable","name":"showInformationMessage","namespace":"VSCodeAPI/window","observed":true,"surface":"{First}"}},{{"declared":true,"id":"{Second}","kind":"callable","name":"showWarningMessage","namespace":"VSCodeAPI/window","observed":true,"surface":"{Second}"}}]}}"#
	))
		.expect("write surface table");

	::Emit::SurfaceTree::Write_Element(&Wind, &WaterDir, "Wind")
		.expect("emit baseline");

	let Out = Wind.join("Configuration/Generated");

	let Baseline =
		std::fs::read_to_string(Out.join("SurfaceTable.ts")).expect("baseline");

	std::fs::write(
		WaterDir.join("Policy.json"),

		format!(
			r#"{{
  "surfaces": [
    {{"Surface":"{Second}","Effect":"Read","Strategy":"Fuzz","Skip":false,"Channel":"MainThreadWindow"}},
    {{"Surface":"{First}","Effect":"Interactive","Strategy":"Mock","Skip":false,"Channel":"MainThreadDialogs"}}
  ]
}}"#
		),
	)
	.expect("write policy");

	Write_Shortcuts(
		&WaterDir,
		&format!(
			r#"{{
  "shortcuts": [
    {{"Surface":"{Second}","Provider":"Native","Kind":"grammar","Entries":[{{"Args":"[\"z\"]","Result":"last"}},{{"Args":"[\"a\"]","Result":"first"}}]}},
    {{"Surface":"{First}","Provider":"Native","Kind":"pure","Entries":[{{"Args":"[]","Result":"null"}}]}}
  ]
}}"#
		),
	);

	std::fs::write(
		WaterDir.join("UI.json"),

		format!(
			r#"{{
  "counts": {{"commands":1,"menus":1,"scenarios":2,"views":0}},
  "scenarios": [
    {{"Id":"menu:window:showWarningMessage","Kind":"menu","Command":"{Second}","Menu":"window","Title":"always"}},
    {{"Id":"command:showInformationMessage","Kind":"command","Command":"{First}","Title":"Show"}}
  ]
}}"#
		),
	)
	.expect("write ui");

	Write_Protocol(
		&WaterDir,
		r#"{
  "dollarMethods": 2,
  "proxyIdentifiers": 1,
  "registerMethods": 0,
  "shapes": 1,
  "shapeNames": ["MainThreadWindowShape"],
  "shapeMethods": {
    "MainThreadWindowShape": ["$showWarningMessage", "$showInformationMessage"],
    "ExtHostWindowShape": []
  }
}"#,
	);

	::Emit::SurfaceTree::Write_Element(&Wind, &WaterDir, "Wind")
		.expect("emit with ledgers");

	for File in [
		"Policy.ts",
		"Protocol.ts",
		"Shortcuts.ts",
		"SurfaceTable.ts",
		"UI.ts",
		"Module.ts",
	] {
		assert!(Out.join(File).is_file(), "{File} must be emitted");
	}

	assert_eq!(
		Baseline,
		std::fs::read_to_string(Out.join("SurfaceTable.ts"))
			.expect("read surface"),
		"SurfaceTable.ts must stay byte-identical when typed tables are added"
	);

	let Policy =
		std::fs::read_to_string(Out.join("Policy.ts")).expect("read policy");

	assert!(Policy.contains("export interface PolicyRow"), "{Policy}");

	assert!(Policy.contains("export const POLICY_TABLE = ["), "{Policy}");

	assert!(
		Policy.find(First).expect("first policy row")
			< Policy.find(Second).expect("second policy row"),
		"policy rows must be sorted by surface: {Policy}"
	);

	assert!(Policy.contains("effect: \"Interactive\""), "{Policy}");

	assert!(Policy.contains("export function FindPolicy"), "{Policy}");

	let Shortcuts = std::fs::read_to_string(Out.join("Shortcuts.ts"))
		.expect("read shortcuts");

	assert!(
		Shortcuts.contains("export const SHORTCUT_TABLE = ["),
		"{Shortcuts}"
	);

	assert!(
		Shortcuts.find(First).expect("first shortcut row")
			< Shortcuts.find(Second).expect("second shortcut row"),
		"shortcut rows must be sorted by surface: {Shortcuts}"
	);

	assert!(Shortcuts.contains("export function FindShortcuts"), "{Shortcuts}");

	let UI = std::fs::read_to_string(Out.join("UI.ts")).expect("read ui");

	assert!(UI.contains("export const UI_SCENARIOS = ["), "{UI}");

	assert!(UI.contains("commands: 1"), "{UI}");

	assert!(UI.contains("menus: 1"), "{UI}");

	assert!(UI.contains("scenarios: 2"), "{UI}");

	assert!(UI.contains("views: 0"), "{UI}");

	assert!(
		UI.find("command:showInformationMessage").expect("command scenario")
			< UI.find("menu:window:showWarningMessage").expect("menu scenario"),
		"UI scenarios must be sorted by id: {UI}"
	);

	assert!(UI.contains("export function FindScenario"), "{UI}");

	let Protocol = std::fs::read_to_string(Out.join("Protocol.ts"))
		.expect("read protocol");

	assert!(
		Protocol.contains("export const PROTOCOL_SHAPES = ["),
		"{Protocol}"
	);

	assert!(
		Protocol.contains("export const PROTOCOL_METHODS = ["),
		"{Protocol}"
	);

	assert!(
		Protocol.find("ExtHostWindowShape").expect("ext host shape")
			< Protocol
				.find("MainThreadWindowShape")
				.expect("main thread shape"),
		"protocol shapes must be sorted by name: {Protocol}"
	);

	assert!(
		Protocol.find("\"$showInformationMessage\"").expect("first method")
			< Protocol.find("\"$showWarningMessage\"").expect("second method"),
		"protocol methods must be sorted per shape: {Protocol}"
	);

	assert!(Protocol.contains("dollarMethods: 2"), "{Protocol}");

	assert!(Protocol.contains("shapeMethods: 2"), "{Protocol}");

	assert!(Protocol.contains("export function FindShape"), "{Protocol}");

	let Module =
		std::fs::read_to_string(Out.join("Module.ts")).expect("read module");

	for Line in [
		"export * from \"./Policy.js\";",
		"export * from \"./Protocol.js\";",
		"export * from \"./Shortcuts.js\";",
		"export * from \"./SurfaceTable.js\";",
		"export * from \"./UI.js\";",
	] {
		assert!(Module.contains(Line), "{Module}");
	}

	let Manifest = std::fs::read_to_string(Out.join(".Water_Emit.json"))
		.expect("read manifest");

	for File in ["Policy.ts", "Protocol.ts", "Shortcuts.ts", "UI.ts"] {
		assert!(Manifest.contains(File), "{Manifest}");
	}

	let Snapshot = [
		"Policy.ts",
		"Protocol.ts",
		"Shortcuts.ts",
		"SurfaceTable.ts",
		"UI.ts",
		"Module.ts",
	]
	.iter()
	.map(|File| std::fs::read_to_string(Out.join(File)).expect("read"))
	.collect::<Vec<_>>();

	::Emit::SurfaceTree::Write_Element(&Wind, &WaterDir, "Wind")
		.expect("re-emit");

	for (File, Before) in [
		"Policy.ts",
		"Protocol.ts",
		"Shortcuts.ts",
		"SurfaceTable.ts",
		"UI.ts",
		"Module.ts",
	]
	.iter()
	.zip(Snapshot.iter())
	{
		assert_eq!(
			Before,
			&std::fs::read_to_string(Out.join(File)).expect("read again"),
			"{File} must be deterministic"
		);
	}
}

/// Checks removing a ledger source removes its stale typed table and stops
/// re-exporting it from `Module.ts` for `SurfaceTree::Write_Element`.
#[test]
fn Write_Element_Removes_Stale_Typed_Tables_When_Source_Removed() {
	let Surface = "VSCodeAPI/languages/registerHoverProvider";

	let (Root, _Mountain, WaterDir) =
		Setup(&[Row(Surface, "exact")], Some(&[Surface]));

	let Wind = Root.path().join("Element/Wind");

	std::fs::create_dir_all(Wind.join("Configuration/Source"))
		.expect("create Wind");

	std::fs::write(
		WaterDir.join("SurfaceTable.json"),

		format!(
			r#"{{"surfaces":[{{"declared":true,"id":"{Surface}","kind":"callable","name":"registerHoverProvider","namespace":"VSCodeAPI/languages","observed":true,"surface":"{Surface}"}}]}}"#
		),
	)
	.expect("write surface table");

	std::fs::write(
		WaterDir.join("Policy.json"),

		format!(
			r#"{{"surfaces":[{{"Surface":"{Surface}","Effect":"Pure","Strategy":"Fuzz","Skip":false,"Channel":""}}]}}"#
		),
	)
	.expect("write policy");

	::Emit::SurfaceTree::Write_Element(&Wind, &WaterDir, "Wind").expect("emit");

	let Out = Wind.join("Configuration/Generated");

	assert!(Out.join("Policy.ts").is_file(), "Policy.ts must be emitted");

	std::fs::remove_file(WaterDir.join("Policy.json")).expect("remove policy");

	::Emit::SurfaceTree::Write_Element(&Wind, &WaterDir, "Wind")
		.expect("re-emit without policy");

	assert!(!Out.join("Policy.ts").exists(), "stale Policy.ts must be removed");

	let Module =
		std::fs::read_to_string(Out.join("Module.ts")).expect("read module");

	assert!(
		!Module.contains("Policy.js"),
		"Module.ts must stop exporting Policy.js: {Module}"
	);

	let Manifest = std::fs::read_to_string(Out.join(".Water_Emit.json"))
		.expect("read manifest");

	assert!(
		!Manifest.contains("Policy.ts"),
		"manifest must drop Policy.ts: {Manifest}"
	);
}

/// Checks malformed optional table artifacts refuse before any Wind file is
/// written.
#[test]
fn Write_Element_Refuses_Malformed_Typed_Tables() {
	let Surface = "VSCodeAPI/languages/registerHoverProvider";

	let (Root, _Mountain, WaterDir) =
		Setup(&[Row(Surface, "exact")], Some(&[Surface]));

	let Wind = Root.path().join("Element/Wind");

	std::fs::create_dir_all(Wind.join("Configuration/Source"))
		.expect("create Wind");

	std::fs::write(
		WaterDir.join("SurfaceTable.json"),

		format!(
			r#"{{"surfaces":[{{"declared":true,"id":"{Surface}","kind":"callable","name":"registerHoverProvider","namespace":"VSCodeAPI/languages","observed":true,"surface":"{Surface}"}}]}}"#
		),
	)
	.expect("write surface table");

	for (File, Text, Expected) in [
		(
			"Policy.json",
			r#"{"surfaces":[{"Surface":"x","Effect":"Wrong","Strategy":"Fuzz","Skip":false,"Channel":""}]}"#,
			"Policy_Invalid:effect:Wrong",
		),
		(
			"Shortcuts.json",
			r#"{"shortcuts":[{"Surface":"x","Provider":"Native","Kind":"wrong","Entries":[]}]}"#,
			"Shortcuts_Invalid:kind:wrong",
		),
		(
			"UI.json",
			r#"{"scenarios":[{"Id":"x","Kind":"wrong","Command":"x"}]}"#,
			"UI_Invalid:kind:wrong",
		),
		(
			"Protocol.json",
			r#"{"shapeMethods":[]}"#,
			"Protocol_Invalid:shapeMethods",
		),
	] {
		for Each in
			["Policy.json", "Shortcuts.json", "UI.json", "Protocol.json"]
		{
			let _ = std::fs::remove_file(WaterDir.join(Each));
		}

		std::fs::write(WaterDir.join(File), Text).expect("write bad table");

		let Error =
			::Emit::SurfaceTree::Write_Element(&Wind, &WaterDir, "Wind")
				.expect_err("must refuse");

		assert!(Error.contains(Expected), "{File}: unexpected error: {Error}");

		assert!(
			!Wind.join("Configuration/Generated/SurfaceTable.ts").exists(),
			"{File}: nothing must be written when a table is malformed"
		);
	}
}

/// A generated Rust tile with a single-use binding is written inlined, and a
/// second write leaves the bytes unchanged.
#[test]
fn emitted_tile_is_inlined_and_stable() {
	let Root = TempDir::new().expect("temp");

	let At = Root.path().join("Tile.rs");

	let Source = "//! tile\npub fn Fn() { let X = 5; g(X); }\n";

	Write::Fn(&At, Source).expect("write");

	let Written = std::fs::read_to_string(&At).expect("read");

	assert!(Written.contains("g(5)"), "got: {Written}");

	assert!(!Written.contains("let X"));

	Write::Fn(&At, Source).expect("again");

	assert_eq!(Written, std::fs::read_to_string(&At).expect("read again"));
}

/// Writes a valid R2P2 `RouteState.json` whose listed surfaces are
/// corroborated `ProductTile` rows with an explicit `Corroboration` object.
fn Write_Cocoon_RouteState(WaterDir:&Path, Product:&[String]) {
	let mut Names = Product.to_vec();

	Names.sort();

	Names.dedup();

	let Count = Names.len();

	let Rows:Vec<serde_json::Value> = Names
		.iter()
		.map(|Surface| {
			serde_json::json!({
				"Classification": "Observed",
				"Corroborated": true,
				"Corroboration": {
					"Agree": true,
					"Independent": true,
					"Sources": ["Harness/Events.json", "Policy.json"],
					"Witness": "fixture witness",
				},
				"From": "Corroborated",
				"Gate": true,
				"Product": true,
				"State": "ProductTile",
				"Surface": Surface,
				"Witness": "fixture witness",
			})
		})
		.collect();

	std::fs::write(
		WaterDir.join("RouteState.json"),
		serde_json::to_string_pretty(&serde_json::json!({
			"counts": {
				"Classified": 0,
				"Corroborated": 0,
				"DriverCandidate": 0,
				"Gap": 0,
				"Observed": 0,
				"ProductTile": Count,
				"total": Count,
			},
			"demotions": [],
			"promotions": [],
			"schema": "RouteState/0.0.1",
			"states": {
				"Classified": [],
				"Corroborated": [],
				"DriverCandidate": [],
				"Gap": [],
				"Observed": [],
				"ProductTile": Names,
			},
			"surfaces": Rows,
		}))
		.expect("route state json"),
	)
	.expect("write route state");
}

/// Writes the minimal Cocoon emitter inputs (Protocol, Policy, Events and
/// corroborated RouteState rows) for three fixture shapes.
fn Write_Cocoon_Fixture(WaterDir:&Path) {
	std::fs::create_dir_all(WaterDir.join("Harness")).expect("create Harness");

	std::fs::write(
		WaterDir.join("Protocol.json"),
		r#"{
  "proxyOrder": [
    "MainThreadCommandsShape",
    "MainThreadLanguageModelToolsShape",
    "MainThreadThemingShape"
  ],
  "shapeMethods": {
    "MainThreadCommandsShape": [
      "$executeCommand",
      "$getCommands",
      "$registerCommand"
    ],
    "MainThreadLanguageModelToolsShape": ["$getTools"],
    "MainThreadThemingShape": []
  }
}"#,
	)
	.expect("write protocol");

	std::fs::write(
		WaterDir.join("Policy.json"),

		r#"{
  "surfaces": [
    {"Surface":"ExtHostRPC/MainThreadCommandsShape","Effect":"Read","Strategy":"Fuzz","Skip":false,"Channel":"","Reason":"r","Witness":["w"],"Evidence":["e"]},
    {"Surface":"ExtHostRPC/MainThreadLanguageModelToolsShape","Effect":"Read","Strategy":"Fuzz","Skip":false,"Channel":"","Reason":"r","Witness":["w"],"Evidence":["e"]},
    {"Surface":"ExtHostRPC/MainThreadThemingShape","Effect":"Read","Strategy":"Fuzz","Skip":false,"Channel":"","Reason":"r","Witness":["w"],"Evidence":["e"]}
  ]
}"#,
	)
	.expect("write policy");

	std::fs::write(
		WaterDir.join("Harness/Events.json"),
		r#"{
  "events": [
    {"Port":"ExtHostRPC/MainThreadCommandsShape/$executeCommand"},
    {"Port":"ExtHostRPC/MainThreadChatSkills/$getTools"},
    {"Port":"ExtHostRPC/MainThreadCommandsShape"}
  ]
}"#,
	)
	.expect("write events");

	Write_Cocoon_RouteState(
		WaterDir,
		&[
			"ExtHostRPC/MainThreadCommandsShape".to_string(),
			"ExtHostRPC/MainThreadLanguageModelToolsShape".to_string(),
			"ExtHostRPC/MainThreadThemingShape".to_string(),
		],
	);
}

/// Checks the Cocoon emitter writes the typed `MainContext.ts` table with
/// per-method classification, alias normalization, counts, manifest and
/// deterministic bytes.
#[test]
fn Cocoon_Emits_MainContext_Table_And_Classification() {
	let Root = TempDir::new().expect("temp");

	let Cocoon = Root.path().join("Element/Cocoon");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&Cocoon).expect("create Cocoon");

	std::fs::create_dir_all(&WaterDir).expect("create Water");

	Write_Cocoon_Fixture(&WaterDir);

	assert_eq!(
		::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir).expect("emit cocoon"),
		1
	);

	let File = Cocoon.join("Configuration/Generated/MainContext.ts");

	let Text = std::fs::read_to_string(&File).expect("read MainContext");

	for Marker in [
		"// Generated by Water; do not edit.",
		"export interface MainContextShapeRow",
		"export interface MainContextMethodRow",
		"export const MAIN_CONTEXT_ROWS",
		"export const MAIN_CONTEXT_METHODS",
		"export const MAIN_CONTEXT_COUNT = 3;",
		"export const METHOD_COUNT = 4;",
		"export const RELAY_COUNT = 4;",
		"export const UPSTREAM_COUNT = 0;",
		"export const DIGEST =",
		"export function Find_Shape(",
		"export function Find_Method(",
		"observed:Harness/Events.json:ExtHostRPC/MainThreadCommandsShape/$executeCommand",
		"observed:Harness/Events.json:ExtHostRPC/MainThreadLanguageModelToolsShape/$getTools",
		"Rest:extHost.protocol:ExtHostRPC/MainThreadCommandsShape/$getCommands",
		"Rest:extHost.protocol:ExtHostRPC/MainThreadCommandsShape/$registerCommand",
	] {
		assert!(Text.contains(Marker), "missing {Marker} in:\n{Text}");
	}

	let Manifest = std::fs::read_to_string(
		Cocoon.join("Configuration/Generated/.Water_Emit.json"),
	)
	.expect("read manifest");

	assert!(Manifest.contains("\"MainContext.ts\""), "manifest: {Manifest}");

	::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir).expect("emit again");

	assert_eq!(Text, std::fs::read_to_string(&File).expect("read again"));
}

/// Checks the Cocoon emitter treats a missing `Harness/Events.json` as no
/// observations: every declared method is still emitted as `Relay` with
/// `Rest:extHost.protocol:` evidence.
#[test]
fn Cocoon_Emits_Relay_When_Events_Missing() {
	let Root = TempDir::new().expect("temp");

	let Cocoon = Root.path().join("Element/Cocoon");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&Cocoon).expect("create Cocoon");

	std::fs::create_dir_all(&WaterDir).expect("create Water");

	Write_Cocoon_Fixture(&WaterDir);

	std::fs::remove_file(WaterDir.join("Harness/Events.json"))
		.expect("remove events");

	assert_eq!(
		::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir).expect("emit cocoon"),
		1
	);

	let Text = std::fs::read_to_string(
		Cocoon.join("Configuration/Generated/MainContext.ts"),
	)
	.expect("read MainContext");

	for Marker in [
		"export const RELAY_COUNT = 4;",
		"export const UPSTREAM_COUNT = 0;",
		"Rest:extHost.protocol:ExtHostRPC/MainThreadCommandsShape/$executeCommand",
		"Rest:extHost.protocol:ExtHostRPC/MainThreadLanguageModelToolsShape/$getTools",
		"Rest:extHost.protocol:ExtHostRPC/MainThreadCommandsShape/$getCommands",
		"Rest:extHost.protocol:ExtHostRPC/MainThreadCommandsShape/$registerCommand",
	] {
		assert!(Text.contains(Marker), "missing {Marker} in:\n{Text}");
	}

	assert!(
		!Text.contains("observed:Harness/Events.json:"),
		"missing Events.json must not produce observed evidence"
	);
}

/// Checks manifest cleanup removes stale generated files and keeps manual ones.
#[test]
fn Cocoon_Manifest_Cleans_Stale_And_Keeps_Manual_Files() {
	let Root = TempDir::new().expect("temp");

	let Cocoon = Root.path().join("Element/Cocoon");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(Cocoon.join("Configuration/Generated"))
		.expect("create generated");

	std::fs::create_dir_all(&WaterDir).expect("create Water");

	Write_Cocoon_Fixture(&WaterDir);

	let Generated = Cocoon.join("Configuration/Generated");

	std::fs::write(
		Generated.join(".Water_Emit.json"),
		r#"{"files":["MainContext.ts","Old.ts"]}"#,
	)
	.expect("write old manifest");

	std::fs::write(Generated.join("Old.ts"), "old").expect("write old");

	std::fs::write(Generated.join("Manual.ts"), "manual")
		.expect("write manual");

	::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir).expect("emit");

	assert!(!Generated.join("Old.ts").exists());

	assert!(Generated.join("Manual.ts").exists());

	assert!(Generated.join("MainContext.ts").exists());
}

/// Checks the Cocoon emitter refuses non-product rows and missing/malformed
/// inputs before writing.
#[test]
fn Cocoon_Refuses_Non_Product_And_Missing_Inputs() {
	let Root = TempDir::new().expect("temp");

	let Cocoon = Root.path().join("Element/Cocoon");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&Cocoon).expect("create Cocoon");

	std::fs::create_dir_all(&WaterDir).expect("create Water");

	Write_Cocoon_Fixture(&WaterDir);

	let Route = WaterDir.join("RouteState.json");

	let Original = std::fs::read_to_string(&Route).expect("read route");

	std::fs::write(
		&Route,
		Original
			.replace("\"State\": \"ProductTile\"", "\"State\": \"Observed\""),
	)
	.expect("write mutated route");

	let Error = ::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir)
		.expect_err("must refuse non-product");

	assert!(
		Error.contains("RouteState_Invalid:non_product:"),
		"unexpected error: {Error}"
	);

	assert!(!Cocoon.join("Configuration/Generated/MainContext.ts").exists());

	std::fs::write(&Route, &Original).expect("restore route");

	let Policy = WaterDir.join("Policy.json");

	let Original_Policy =
		std::fs::read_to_string(&Policy).expect("read policy");

	std::fs::write(
		&Policy,

		r#"{"surfaces":[{"Surface":"ExtHostRPC/MainThreadCommandsShape","Reason":"r","Witness":["w"],"Evidence":["e"]}]}"#,
	)
	.expect("write short policy");

	let Error = ::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir)
		.expect_err("must refuse missing policy row");

	assert!(
		Error.contains(
			"Policy_Missing:ExtHostRPC/MainThreadLanguageModelToolsShape"
		),
		"unexpected error: {Error}"
	);

	std::fs::write(&Policy, &Original_Policy).expect("restore policy");

	let Protocol = WaterDir.join("Protocol.json");

	let Original_Protocol =
		std::fs::read_to_string(&Protocol).expect("read protocol");

	std::fs::remove_file(&Protocol).expect("remove protocol");

	let Error = ::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir)
		.expect_err("must refuse missing protocol");

	assert!(Error.contains("Protocol_Missing"), "unexpected error: {Error}");

	std::fs::write(&Protocol, r#"{"proxyOrder":[]}"#)
		.expect("write bad protocol");

	let Error = ::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir)
		.expect_err("must refuse empty proxyOrder");

	assert!(
		Error.contains("Protocol_Invalid:empty_proxyOrder")
			|| Error.contains("Protocol_Invalid:shapeMethods"),
		"unexpected error: {Error}"
	);

	std::fs::write(&Protocol, &Original_Protocol).expect("restore protocol");
}

/// Checks `Emit::Fn` writes the sibling `Cocoon/Configuration/Generated/`
/// `MainContext.ts` when a Cocoon directory exists.
#[test]
fn Fn_Emits_Cocoon_MainContext_When_Sibling_Exists() {
	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(Surface, "exact")], Some(&[Surface]));

	let Cocoon = Root.path().join("Element/Cocoon");

	std::fs::create_dir_all(Cocoon.join("Configuration"))
		.expect("create Cocoon");

	Write_Cocoon_Fixture(&WaterDir);

	Write_Cocoon_RouteState(
		&WaterDir,
		&[
			Surface.to_string(),
			"ExtHostRPC/MainThreadCommandsShape".to_string(),
			"ExtHostRPC/MainThreadLanguageModelToolsShape".to_string(),
			"ExtHostRPC/MainThreadThemingShape".to_string(),
		],
	);

	Emit::Fn(&Mountain, &WaterDir).expect("emit");

	let File = Cocoon.join("Configuration/Generated/MainContext.ts");

	let Text = std::fs::read_to_string(&File).expect("read MainContext");

	assert!(Text.contains("export const MAIN_CONTEXT_ROWS"));

	assert!(Text.contains("export const METHOD_COUNT = 4;"));
}

/// Checks the Cocoon emitter reads `RouteState.json` from the `Target`
/// subdirectory when the direct ledger is absent.
#[test]
fn Cocoon_Reads_RouteState_From_Target_Subdirectory() {
	let Root = TempDir::new().expect("temp");

	let Cocoon = Root.path().join("Element/Cocoon");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&Cocoon).expect("create Cocoon");

	std::fs::create_dir_all(WaterDir.join("Target")).expect("create Target");

	Write_Cocoon_Fixture(&WaterDir);

	let Target = WaterDir.join("Target/RouteState.json");

	std::fs::rename(&WaterDir.join("RouteState.json"), &Target)
		.expect("move route state");

	assert_eq!(
		::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir)
			.expect("emit cocoon from Target"),
		1
	);

	let Text = std::fs::read_to_string(
		Cocoon.join("Configuration/Generated/MainContext.ts"),
	)
	.expect("read MainContext");

	assert!(Text.contains("export const MAIN_CONTEXT_COUNT = 3;"));

	assert!(Text.contains("export const METHOD_COUNT = 4;"));
}

/// Checks the Cocoon emitter output is byte-identical when protocol, policy,
/// events and route rows arrive in a different order.
#[test]
fn Cocoon_Output_Is_Deterministic_Across_Input_Order() {
	let Root = TempDir::new().expect("temp");

	let Cocoon = Root.path().join("Element/Cocoon");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&Cocoon).expect("create Cocoon");

	std::fs::create_dir_all(&WaterDir).expect("create Water");

	Write_Cocoon_Fixture(&WaterDir);

	::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir).expect("emit cocoon");

	let File = Cocoon.join("Configuration/Generated/MainContext.ts");

	let Manifest = Cocoon.join("Configuration/Generated/.Water_Emit.json");

	let First = std::fs::read_to_string(&File).expect("read MainContext");

	let First_Manifest =
		std::fs::read_to_string(&Manifest).expect("read manifest");

	std::fs::write(
		WaterDir.join("Protocol.json"),
		r#"{
  "proxyOrder": [
    "MainThreadThemingShape",
    "MainThreadLanguageModelToolsShape",
    "MainThreadCommandsShape"
  ],
  "shapeMethods": {
    "MainThreadCommandsShape": [
      "$registerCommand",
      "$getCommands",
      "$executeCommand"
    ],
    "MainThreadLanguageModelToolsShape": ["$getTools"],
    "MainThreadThemingShape": []
  }
}"#,
	)
	.expect("rewrite protocol");

	std::fs::write(
		WaterDir.join("Policy.json"),

		r#"{
  "surfaces": [
    {"Surface":"ExtHostRPC/MainThreadThemingShape","Reason":"r","Witness":["w"],"Evidence":["e"]},
    {"Surface":"ExtHostRPC/MainThreadLanguageModelToolsShape","Reason":"r","Witness":["w"],"Evidence":["e"]},
    {"Surface":"ExtHostRPC/MainThreadCommandsShape","Reason":"r","Witness":["w"],"Evidence":["e"]}
  ]
}"#,
	)
	.expect("rewrite policy");

	std::fs::write(
		WaterDir.join("Harness/Events.json"),
		r#"{
  "events": [
    {"Port":"ExtHostRPC/MainThreadCommandsShape"},
    {"Port":"ExtHostRPC/MainThreadChatSkills/$getTools"},
    {"Port":"ExtHostRPC/MainThreadCommandsShape/$executeCommand"}
  ]
}"#,
	)
	.expect("rewrite events");

	let Route = WaterDir.join("RouteState.json");

	let RouteText = std::fs::read_to_string(&Route).expect("read route");

	let mut Value:serde_json::Value =
		serde_json::from_str(&RouteText).expect("parse route");

	if let Some(Rows) =
		Value.get_mut("surfaces").and_then(|Item| Item.as_array_mut())
	{
		Rows.reverse();
	}

	std::fs::write(
		&Route,
		serde_json::to_string_pretty(&Value).expect("serialize route"),
	)
	.expect("rewrite route");

	::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir).expect("re-emit cocoon");

	assert_eq!(
		First,
		std::fs::read_to_string(&File).expect("read MainContext again"),
		"MainContext.ts must be deterministic across input order"
	);

	assert_eq!(
		First_Manifest,
		std::fs::read_to_string(&Manifest).expect("read manifest again"),
		".Water_Emit.json must be deterministic across input order"
	);
}

/// Checks the Cocoon emitter refuses malformed Policy and Events artifacts
/// before writing.
#[test]
fn Cocoon_Refuses_Malformed_Policy_And_Events() {
	let Root = TempDir::new().expect("temp");

	let Cocoon = Root.path().join("Element/Cocoon");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&Cocoon).expect("create Cocoon");

	std::fs::create_dir_all(&WaterDir).expect("create Water");

	Write_Cocoon_Fixture(&WaterDir);

	let Policy = WaterDir.join("Policy.json");

	let Original_Policy =
		std::fs::read_to_string(&Policy).expect("read policy");

	std::fs::write(&Policy, "{ not json").expect("write bad policy");

	let Error = ::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir)
		.expect_err("must refuse malformed policy");

	assert!(Error.contains("Policy_Invalid:"), "unexpected error: {Error}");

	std::fs::write(
		&Policy,

		r#"{"surfaces":[{"Surface":"ExtHostRPC/MainThreadCommandsShape","Reason":"r","Witness":[],"Evidence":["e"]}]}"#,
	)
	.expect("write policy without witness");

	let Error = ::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir)
		.expect_err("must refuse missing policy witness");

	assert!(
		Error.contains(
			"Policy_Invalid:witness:ExtHostRPC/MainThreadCommandsShape"
		),
		"unexpected error: {Error}"
	);

	std::fs::write(&Policy, &Original_Policy).expect("restore policy");

	let Events = WaterDir.join("Harness/Events.json");

	let Original_Events =
		std::fs::read_to_string(&Events).expect("read events");

	std::fs::write(&Events, "{ not json").expect("write bad events");

	let Error = ::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir)
		.expect_err("must refuse malformed events");

	assert!(Error.contains("Events_Invalid:"), "unexpected error: {Error}");

	std::fs::write(&Events, r#"{"events":{}}"#)
		.expect("write bad events shape");

	let Error = ::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir)
		.expect_err("must refuse events without array");

	assert!(
		Error.contains("Events_Invalid:events"),
		"unexpected error: {Error}"
	);

	std::fs::write(&Events, &Original_Events).expect("restore events");

	assert!(
		!Cocoon.join("Configuration/Generated/MainContext.ts").exists(),
		"malformed inputs must not write MainContext.ts"
	);
}

/// Checks the Cocoon emitter refuses malformed Protocol and RouteState
/// artifacts, missing corroboration and duplicate rows before writing.
#[test]
fn Cocoon_Refuses_Malformed_Protocol_And_RouteState() {
	let Root = TempDir::new().expect("temp");

	let Cocoon = Root.path().join("Element/Cocoon");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&Cocoon).expect("create Cocoon");

	std::fs::create_dir_all(&WaterDir).expect("create Water");

	Write_Cocoon_Fixture(&WaterDir);

	let Protocol = WaterDir.join("Protocol.json");

	let Original_Protocol =
		std::fs::read_to_string(&Protocol).expect("read protocol");

	std::fs::write(&Protocol, "{ not json").expect("write bad protocol");

	let Error = ::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir)
		.expect_err("must refuse malformed protocol");

	assert!(Error.contains("Protocol_Invalid:"), "unexpected error: {Error}");

	std::fs::write(
		&Protocol,

		r#"{"proxyOrder":["MainThreadCommandsShape","MainThreadCommandsShape"],"shapeMethods":{"MainThreadCommandsShape":[]}}"#,
	)
	.expect("write duplicate shape protocol");

	let Error = ::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir)
		.expect_err("must refuse duplicate protocol shape");

	assert!(
		Error.contains("Protocol_Invalid:duplicate:MainThreadCommandsShape"),
		"unexpected error: {Error}"
	);

	std::fs::write(
		&Protocol,

		r#"{"proxyOrder":["MainThreadCommandsShape"],"shapeMethods":{"MainThreadCommandsShape":["$getCommands","$getCommands"]}}"#,
	)
	.expect("write duplicate method protocol");

	let Error = ::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir)
		.expect_err("must refuse duplicate protocol method");

	assert!(
		Error.contains(
			"Protocol_Invalid:duplicate_method:MainThreadCommandsShape"
		),
		"unexpected error: {Error}"
	);

	std::fs::write(
		&Protocol,

		r#"{"proxyOrder":["MainThreadCommandsShape"],"shapeMethods":{"MainThreadCommandsShape":["getCommands"]}}"#,
	)
	.expect("write non-dollar protocol method");

	let Error = ::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir)
		.expect_err("must refuse non-dollar protocol method");

	assert!(
		Error.contains("Protocol_Invalid:method:MainThreadCommandsShape"),
		"unexpected error: {Error}"
	);

	std::fs::write(&Protocol, &Original_Protocol).expect("restore protocol");

	let Route = WaterDir.join("RouteState.json");

	let Original_Route = std::fs::read_to_string(&Route).expect("read route");

	std::fs::write(&Route, "{ not json").expect("write bad route");

	let Error = ::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir)
		.expect_err("must refuse malformed route");

	assert!(Error.contains("RouteState_Invalid:"), "unexpected error: {Error}");

	std::fs::write(
		&Route,
		Original_Route
			.replace("\"Corroboration\": {", "\"Ignored_Corroboration\": {"),
	)
	.expect("write route without corroboration");

	let Error = ::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir)
		.expect_err("must refuse missing corroboration object");

	assert!(
		Error.contains(
			"RouteState_Invalid:corroboration:ExtHostRPC/MainThreadCommandsShape"
		),
		"unexpected error: {Error}"
	);

	std::fs::write(
		&Route,
		Original_Route
			.replace("\"Witness\": \"fixture witness\"", "\"Witness\": \"\""),
	)
	.expect("write route without witness");

	let Error = ::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir)
		.expect_err("must refuse empty corroboration witness");

	assert!(
		Error.contains(
			"RouteState_Invalid:witness:ExtHostRPC/MainThreadCommandsShape"
		),
		"unexpected error: {Error}"
	);

	std::fs::write(
		&Route,
		Original_Route
			.replace("\"Independent\": true", "\"Independent\": false"),
	)
	.expect("write route not independent");

	let Error = ::Emit::Cocoon::Write_Cocoon(&Cocoon, &WaterDir)
		.expect_err("must refuse non-independent corroboration");

	assert!(
		Error.contains(
			"RouteState_Invalid:non_product:ExtHostRPC/MainThreadCommandsShape"
		),
		"unexpected error: {Error}"
	);

	std::fs::write(&Route, &Original_Route).expect("restore route");

	assert!(
		!Cocoon.join("Configuration/Generated/MainContext.ts").exists(),
		"malformed inputs must not write MainContext.ts"
	);
}

/// Checks `Emit::Fn` refuses a non-product Cocoon protocol surface before
/// writing Mountain or Cocoon trees.
#[test]
fn Fn_Refuses_Non_Product_Cocoon_Surface_Before_Writing() {
	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(Surface, "exact")], Some(&[Surface]));

	let Cocoon = Root.path().join("Element/Cocoon");

	std::fs::create_dir_all(&Cocoon).expect("create Cocoon");

	Write_Cocoon_Fixture(&WaterDir);

	Write_RouteState_Rows(
		&WaterDir,
		&[
			(Surface, "ProductTile"),
			("ExtHostRPC/MainThreadCommandsShape", "ProductTile"),
			("ExtHostRPC/MainThreadLanguageModelToolsShape", "ProductTile"),
			("ExtHostRPC/MainThreadThemingShape", "Observed"),
		],
	);

	let Error = Emit::Fn(&Mountain, &WaterDir)
		.expect_err("must refuse non-product Cocoon surface");

	assert!(
		Error.contains("Emit refused: Non_Product_Surface:"),
		"unexpected error: {Error}"
	);

	assert!(
		Error.contains("ExtHostRPC/MainThreadThemingShape"),
		"unexpected error: {Error}"
	);

	assert!(
		!Generated(&Mountain).join("Surfaces.rs").exists(),
		"Mountain must not be written before the Cocoon gate passes"
	);

	assert!(
		!Cocoon.join("Configuration/Generated/MainContext.ts").exists(),
		"Cocoon must not be written when the gate refuses"
	);
}

/// Proves `Emit::Override_Root` prefers the direct `<WaterDir>/Override/Water`
/// tree, falls back to the sibling `<WaterDir>/../Override/Water` layout used
/// by the `Target` output, and otherwise returns the direct path.
#[test]
fn Override_Root_Falls_Back_To_Sibling() {
	let Root = tempfile::tempdir().expect("temp dir");

	let WaterDir = Root.path().join("Water");

	let Direct = WaterDir.join("Override").join("Water");

	let Sibling = Root.path().join("Override").join("Water");

	assert_eq!(
		::Emit::Emit::Override_Root(&WaterDir),
		Direct,
		"missing trees resolve to the direct path"
	);

	std::fs::create_dir_all(&Sibling).expect("create sibling override tree");

	assert_eq!(
		::Emit::Emit::Override_Root(&WaterDir),
		Sibling,
		"sibling override tree is used when the direct tree is absent"
	);

	std::fs::create_dir_all(&Direct).expect("create direct override tree");

	assert_eq!(
		::Emit::Emit::Override_Root(&WaterDir),
		Direct,
		"direct override tree wins over the sibling"
	);
}

/// Proves pre-existing hand-authored override modules in the destination tree
/// are preserved and indexed into `Override/Module.rs` and
/// `Override/Matrix.rs` alongside source-copied modules.
#[test]
fn Emit_Preserves_And_Indexes_Destination_Authored_Files() {
	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (_Root, Mountain, WaterDir) =
		Setup(&[Row(Surface, "exact")], Some(&[Surface]));

	let OverrideOut =
		Mountain.join("Configuration").join("Override").join("Water");

	std::fs::create_dir_all(Override_Root(&WaterDir))
		.expect("create source override root");

	std::fs::create_dir_all(&OverrideOut).expect("create destination override");

	let HandPath = OverrideOut.join("HandAuthored.rs");

	std::fs::write(
		&HandPath,
		"pub const TILE:&str = \"Mountain/HandAuthored\";\npub const SURFACE:&str = \
		 \"VSCodeAPI/hand\";\npub const MATCH:&str = \"override\";\n",
	)
	.expect("write hand-authored override");

	Emit::Fn(&Mountain, &WaterDir).expect("emit");

	assert!(HandPath.is_file(), "hand-authored file must be preserved");

	assert_eq!(
		std::fs::read_to_string(&HandPath).expect("read hand-authored"),
		"pub const TILE:&str = \"Mountain/HandAuthored\";\npub const SURFACE:&str = \
		 \"VSCodeAPI/hand\";\npub const MATCH:&str = \"override\";\n",
		"hand-authored file must not be overwritten"
	);

	let Module = std::fs::read_to_string(OverrideOut.join("Module.rs"))
		.expect("override module index");

	assert!(
		Module.contains("HandAuthored"),
		"destination-authored module must be indexed: {Module}"
	);

	let Matrix = std::fs::read_to_string(OverrideOut.join("Matrix.rs"))
		.expect("override matrix");

	assert!(
		Squash(&Matrix).contains(&Squash(
			"(\"Mountain/HandAuthored\", \"VSCodeAPI/hand\", \"override\",)"
		)),
		"destination-authored row must be in the matrix: {Matrix}"
	);
}

/// Proves `SurfaceTree::Write_Element` retains a dictionary alias row by its
/// exact product `id` even when only the canonical `surface` is not a
/// `ProductTile`, while dropping rows that are not product-relevant.
#[test]
fn Write_Element_Retains_Alias_Rows_By_Exact_Product_Id() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Element = Root.path().join("Element/Wind");

	std::fs::create_dir_all(Element.join("Configuration"))
		.expect("create element");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(&WaterDir).expect("create water");

	let AliasID = "VSCodeAPI/languages/registerHoverProvider";

	let Canonical = "registerHoverProvider";

	let Dropped = "VSCodeAPI/dropped";

	std::fs::write(
		WaterDir.join("SurfaceTable.json"),

		format!(
			r#"{{"surfaces":[
				{{"declared":true,"id":"{AliasID}","kind":"callable","name":"registerHoverProvider","namespace":"VSCodeAPI/languages","observed":true,"surface":"{Canonical}"}},
				{{"declared":true,"id":"{Dropped}","kind":"callable","name":"dropped","namespace":"VSCodeAPI","observed":true,"surface":"{Dropped}"}}
			]}}"#
		),
	)
	.expect("write surface table");

	Write_RouteState(&WaterDir, &[AliasID.to_string()]);

	let Count = ::Emit::SurfaceTree::Write_Element(&Element, &WaterDir, "Wind")
		.expect("write element surface tree");

	assert!(Count >= 1);

	let Table = std::fs::read_to_string(
		Element.join("Configuration/Generated/SurfaceTable.ts"),
	)
	.expect("read SurfaceTable.ts");

	assert!(Table.contains(AliasID), "alias id must be retained: {Table}");

	assert!(
		Table.contains(Canonical),
		"canonical surface must be rendered: {Table}"
	);

	assert!(
		!Table.contains(Dropped),
		"non-product row must be dropped: {Table}"
	);
}
