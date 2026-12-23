//! # Emit::Test::Route: route-table emission, refusal and determinism
//!
//! ## Contract
//!
//! - Proves `Emit::Fn` emits Mountain's
//!   `Configuration/Generated/Water/Route.rs` and the Water ledger
//!   `Summary.json` when `RouteState.json` carries a `routes` section: only
//!   `Valid` rows in `ProductTile` or `DriverCandidate` state become `ROUTES`
//!   rows sorted by `ID`, invalid combination reasons become sorted
//!   `INVARIANTS`, counts match the ledger, `DIGEST` is 64 hex, `Find(ID)` is
//!   emitted and `Module.rs` indexes `Route`; `Summary.json` carries the route
//!   summary counts and the reverse artifact list derived from the reverse pass
//!   output (`Reverse.json`), pinned to the 7 checked-in
//!   `Emit/Summary.json` paths.
//! - Proves an absent `routes` section emits no `Route.rs` or `Summary.json`
//!   and keeps the existing emitted file count unchanged.
//! - Proves `Summary::Reverse_Artifacts` reads `Reverse.json` `artifacts` first,
//!   falls back to the sorted generated `.rs` stubs, and returns an empty list
//!   when no reverse output exists.
//! - Proves malformed route rows, a non-array `routes` section, a `ProductTile`
//!   row whose status is not `Valid` and a `routes` section with no
//!   product/valid rows are refused before any write.
//! - Proves `Route.rs` bytes and digest are deterministic across input row
//!   order and change when route evidence changes.
//!
//! ## Limits
//!
//! - Fixture-based tests over temporary directories and a local `rustc` compile
//!   of the generated tree; they do not read the real Mountain tree.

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

use serde_json::{Value, json};
use tempfile::TempDir;
use ::Emit::{Emit, Route};

/// The checked-in `Emit/Summary.json` manifest.
fn Checked_Summary() -> Value {
	serde_json::from_str(include_str!("../Summary.json"))
		.expect("Emit/Summary.json parses")
}

/// The canonical reverse-pass artifact paths pinned by `Emit/Summary.json`;
/// tests derive the reverse fixture from that single checked-in list instead
/// of keeping another literal copy.
fn Checked_Artifacts() -> Vec<String> {
	Checked_Summary()["reverse"]["artifacts"]
		.as_array()
		.expect("checked reverse artifacts")
		.iter()
		.map(|Item| Item.as_str().expect("artifact path").to_string())
		.collect()
}

/// Proves the reverse artifact list is derived from the reverse pass output:
/// `Reverse.json` first, else the generated stub files.
#[test]
fn Summary_Reverse_Artifacts_Derive_From_Reverse_Output() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path();

	assert!(
		::Emit::Summary::Reverse_Artifacts(Dir).is_empty(),
		"no reverse output yields no artifacts"
	);

	let Generated = Dir.join("Reverse/Mountain/Generated");

	std::fs::create_dir_all(&Generated).expect("create generated dir");

	std::fs::write(Generated.join("hoverProvider.rs"), "// stub\n")
		.expect("write stub");

	std::fs::write(Generated.join("Matrix.rs"), "// matrix\n")
		.expect("write matrix");

	assert_eq!(
		::Emit::Summary::Reverse_Artifacts(Dir),
		vec![
			"Reverse/Mountain/Generated/Matrix.rs".to_string(),
			"Reverse/Mountain/Generated/hoverProvider.rs".to_string(),
		],
		"generated stubs derive the sorted artifact list"
	);

	std::fs::write(
		Dir.join("Reverse.json"),
		serde_json::to_string(&json!({
			"artifacts": [
				"Reverse/Mountain/Generated/Module.rs",
				"Reverse/Mountain/Generated/Matrix.rs",
			],
		}))
		.expect("reverse json"),
	)
	.expect("write reverse ledger");

	assert_eq!(
		::Emit::Summary::Reverse_Artifacts(Dir),
		vec![
			"Reverse/Mountain/Generated/Matrix.rs".to_string(),
			"Reverse/Mountain/Generated/Module.rs".to_string(),
		],
		"Reverse.json artifacts win over generated stubs"
	);
}

/// Builds one map row JSON string for `Candidate`.
fn Map_Row(Candidate:&str) -> String {
	format!(
		r#"{{
	"candidate": "{Candidate}",
	"match": "exact",
	"score": 1,
	"surface": "{Candidate}",
	"tile": "Mountain/{Candidate}"
}}"#
	)
}

/// Builds one route ledger row.
fn Route_Row(
	ID:&str,
	Kind:&str,
	Status:&str,
	State:&str,
	Reason:&str,
	Evidence:&str,
) -> Value {
	json!({
		"Compile": "Static",
		"Evidence": Evidence,
		"ExtensionHost": "CocoonNode",
		"ID": ID,
		"Kind": Kind,
		"Reason": Reason,
		"Route": ID,
		"Shell": "Tauri",
		"State": State,
		"Status": Status,
		"Transport": "TauriIPC",
		"Workbench": "Static",
	})
}

/// Writes a valid R2P2 `RouteState.json` whose listed surfaces are all
/// corroborated `ProductTile` rows, optionally with a `routes` section.
fn Write_RouteState(WaterDir:&Path, Surfaces:&[&str], Routes:Option<&[Value]>) {
	let mut Names:Vec<String> =
		Surfaces.iter().map(|Item| (*Item).to_string()).collect();

	Names.sort();

	Names.dedup();

	let Count = Names.len();

	let Surface_Rows:Vec<Value> = Names
		.iter()
		.map(|Surface| {
			json!({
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
				"Witness": Value::Null,
			})
		})
		.collect();

	let mut Document = json!({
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
		"surfaces": Surface_Rows,
	});

	if let Some(Routes) = Routes {
		Document["routes"] = json!(Routes);
	}

	std::fs::write(
		WaterDir.join("RouteState.json"),
		serde_json::to_string_pretty(&Document).expect("route state json"),
	)
	.expect("write route state");
}

/// Creates a temporary Mountain/Water layout with one dictionary surface, an
/// optional route section and the canonical reverse output ledger.
fn Setup(
	Surfaces:&[&str],
	Routes:Option<&[Value]>,
) -> (TempDir, PathBuf, PathBuf) {
	let Root = tempfile::tempdir().expect("temp dir");

	let Mountain = Root.path().join("Element/Mountain");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(Mountain.join("Configuration/Source"))
		.expect("create Mountain");

	std::fs::create_dir_all(WaterDir.join("Map")).expect("create Map");

	let Rows:Vec<String> = Surfaces.iter().map(|Item| Map_Row(Item)).collect();

	std::fs::write(
		WaterDir.join("Map/Mountain.json"),
		format!("{{\"files\":[{}],\"route\":\"Mountain\"}}", Rows.join(",")),
	)
	.expect("write map");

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

	Write_RouteState(&WaterDir, Surfaces, Routes);

	std::fs::write(
		WaterDir.join("Reverse.json"),
		serde_json::to_string_pretty(&json!({
			"artifacts": Checked_Artifacts(),
		}))
		.expect("reverse json"),
	)
	.expect("write reverse ledger");

	(Root, Mountain, WaterDir)
}

/// The generated output directory under a temporary `Mountain` root.
fn Generated(Mountain:&Path) -> PathBuf {
	Mountain.join("Configuration").join("Generated").join("Water")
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

/// The fixture route rows used by emission and determinism tests.
fn Fixture_Routes() -> Vec<Value> {
	vec![
		Route_Row(
			"R2",
			"Route",
			"Valid",
			"ProductTile",
			"Tauri webview + vanilla Node server; verified HTTP 200",
			"Route-Matrix-2026-12-18.md §2 R2",
		),
		Route_Row(
			"R4",
			"Route",
			"Gate",
			"Classified",
			"Static workbench no extension host; route branch not wired",
			"Route-Matrix-2026-12-18.md §2 R4",
		),
		Route_Row(
			"Combination/Tauri-Static-CocoonNode-TauriIPC",
			"Combination",
			"Valid",
			"DriverCandidate",
			"valid combination",
			"Route-Matrix-2026-12-18.md §4",
		),
		Route_Row(
			"Combination/Electron-Static-CocoonNode-TauriIPC",
			"Combination",
			"Invalid",
			"Classified",
			"Invalid_Route: Shell=Electron: Workbench=Static cannot use Shell=Electron",
			"Route-Matrix-2026-12-18.md §4",
		),
		Route_Row(
			"Profile/debug",
			"Profile",
			"Valid",
			"DriverCandidate",
			"profile maps Sidecar",
			"Route-Matrix-2026-12-18.md §5",
		),
		Route_Row(
			"Overlay/Bundled",
			"Overlay",
			"Valid",
			"DriverCandidate",
			"overlay maps Bundled",
			"Variants-2026-12-18.md §6",
		),
	]
}

/// Proves `Emit::Fn` emits a sorted product route table, invariant list,
/// counts, digest, lookup and module index that compile.
#[test]
fn Fn_Emits_Route_Table_And_Module_Index() {
	let Routes = Fixture_Routes();

	let (Root, Mountain, WaterDir) =
		Setup(&["VSCodeAPI/window/showInformationMessage"], Some(&Routes));

	assert_eq!(
		Emit::Fn(&Mountain, &WaterDir).expect("emit"),
		6,
		"1 surface + contract + module + matrix + route + surfaces"
	);

	let Out = Generated(&Mountain);

	let RoutePath = Out.join("Route.rs");

	assert!(RoutePath.is_file(), "Route.rs must be emitted");

	let SummaryPath = WaterDir.join("Summary.json");

	assert!(SummaryPath.is_file(), "Summary.json must be emitted");

	let Summary:Value =
		serde_json::from_str(&std::fs::read_to_string(&SummaryPath).expect("read summary"))
			.expect("Summary.json parses");

	let Selection = Route::Read(&WaterDir).expect("read routes");

	let Artifacts = ::Emit::Summary::Reverse_Artifacts(&WaterDir);

	assert_eq!(
		Artifacts,
		Checked_Artifacts(),
		"reverse artifact list must come from the reverse pass output"
	);

	assert_eq!(
		Summary,
		::Emit::Summary::Document(&Selection, &Artifacts)
	);

	let Checked = Checked_Summary();

	assert_eq!(
		Summary["reverse"]["artifacts"],
		Checked["reverse"]["artifacts"],
		"emitted reverse artifacts must keep the 7 checked-in paths"
	);

	assert_eq!(
		Summary["route"]["counts"]["total"].as_u64(),
		Some(Selection.Total as u64)
	);

	let Text = std::fs::read_to_string(&RoutePath).expect("read route");

	Parse("Route.rs", &Text);

	let Flat = Squash(&Text);

	for Field in [
		"pubstructRow",
		"pubconstROUTES:&[Row]=&[",
		"pubconstINVARIANTS:&[&str]=&[",
		"pubconstCOUNT:usize=4usize;",
		"pubconstTOTAL_COUNT:usize=6usize;",
		"pubconstINVALID_COUNT:usize=1usize;",
		"pubconstDIGEST:&str",
		"pubfnFind(ID:&str)->Option<&'staticRow>",
	] {
		assert!(Flat.contains(Field), "missing {Field}: {Text}");
	}

	assert!(
		Flat.contains(&Squash(
			"Row{ID:\"R2\",Kind:\"Route\",Route:\"R2\",Shell:\"Tauri\",\
			 Workbench:\"Static\",ExtensionHost:\"CocoonNode\",\
			 Transport:\"TauriIPC\",Compile:\"Static\",Status:\"Valid\",\
			 State:\"ProductTile\",\
			 Reason:\"Tauri webview + vanilla Node server; verified HTTP 200\",\
			 Evidence:\"Route-Matrix-2026-12-18.md §2 R2\",}"
		)),
		"{Text}"
	);

	assert!(
		Flat.contains(&Squash(
			"Row{ID:\"Combination/Tauri-Static-CocoonNode-TauriIPC\",\
			 Kind:\"Combination\",Route:\"Combination/Tauri-Static-CocoonNode-TauriIPC\",\
			 Shell:\"Tauri\",Workbench:\"Static\",ExtensionHost:\"CocoonNode\",\
			 Transport:\"TauriIPC\",Compile:\"Static\",Status:\"Valid\",\
			 State:\"DriverCandidate\",Reason:\"valid combination\",\
			 Evidence:\"Route-Matrix-2026-12-18.md §4\",}"
		)),

		"{Text}"
	);

	assert!(
		Flat.contains(&Squash(
			"Row{ID:\"Profile/debug\",Kind:\"Profile\",Route:\"Profile/debug\",\
			 Shell:\"Tauri\",Workbench:\"Static\",ExtensionHost:\"CocoonNode\",\
			 Transport:\"TauriIPC\",Compile:\"Static\",Status:\"Valid\",\
			 State:\"DriverCandidate\",Reason:\"profile maps Sidecar\",\
			 Evidence:\"Route-Matrix-2026-12-18.md §5\",}"
		)),
		"{Text}"
	);

	assert!(
		Flat.contains(&Squash(
			"Row{ID:\"Overlay/Bundled\",Kind:\"Overlay\",Route:\"Overlay/Bundled\",\
			 Shell:\"Tauri\",Workbench:\"Static\",ExtensionHost:\"CocoonNode\",\
			 Transport:\"TauriIPC\",Compile:\"Static\",Status:\"Valid\",\
			 State:\"DriverCandidate\",Reason:\"overlay maps Bundled\",\
			 Evidence:\"Variants-2026-12-18.md §6\",}"
		)),
		"{Text}"
	);

	assert!(
		!Flat.contains(&Squash("Row{ID:\"R4\"")),
		"gate route must not enter the product table: {Text}"
	);

	assert!(
		!Flat.contains(&Squash("Row{ID:\"Combination/Electron")),
		"invalid combination must not enter the product table: {Text}"
	);

	assert!(
		Flat.contains(&Squash(
			"\"Invalid_Route: Shell=Electron: Workbench=Static cannot use \
			 Shell=Electron\""
		)),
		"invalid combination reason must be preserved in INVARIANTS: {Text}"
	);

	let CombinationAt = Flat
		.find(&Squash("Row{ID:\"Combination/Tauri"))
		.expect("combination row");

	let OverlayAt =
		Flat.find(&Squash("Row{ID:\"Overlay/Bundled\"")).expect("overlay row");

	let ProfileAt =
		Flat.find(&Squash("Row{ID:\"Profile/debug\"")).expect("profile row");

	assert!(
		CombinationAt < OverlayAt
			&& OverlayAt < ProfileAt
			&& ProfileAt
				< Flat.find(&Squash("Row{ID:\"R2\"")).expect("route row"),
		"route rows must be sorted by ID: {Text}"
	);

	let _Digest = Named_Digest(&Text, "DIGEST");

	let Module =
		std::fs::read_to_string(Out.join("Module.rs")).expect("module");

	let ModuleFlat = Squash(&Module);

	assert!(ModuleFlat.contains(&Squash("#[path = \"Route.rs\"]")), "{Module}");

	assert!(ModuleFlat.contains("pubmodRoute;"), "{Module}");

	let Rlib = Root.path().join("libGeneratedRoute.rlib");

	let Output = std::process::Command::new("rustc")
		.args([
			"--edition",
			"2024",
			"--crate-type",
			"lib",
			"--crate-name",
			"GeneratedRoute",
		])
		.arg("-o")
		.arg(&Rlib)
		.arg(Out.join("Module.rs"))
		.output()
		.expect("run rustc");

	assert!(
		Output.status.success(),
		"generated tree with Route.rs must compile:\n{}",
		String::from_utf8_lossy(&Output.stderr)
	);

	drop(Root);
}

/// Proves an absent `routes` section emits no `Route.rs` or `Summary.json` and
/// preserves the existing file count.
#[test]
fn Fn_Omits_Route_Table_When_Routes_Absent() {
	let (Root, Mountain, WaterDir) =
		Setup(&["VSCodeAPI/window/showInformationMessage"], None);

	assert_eq!(
		Emit::Fn(&Mountain, &WaterDir).expect("emit"),
		5,
		"1 surface + contract + module + matrix + surfaces"
	);

	let Out = Generated(&Mountain);

	assert!(!Out.join("Route.rs").exists(), "Route.rs must not be emitted");

	assert!(
		!WaterDir.join("Summary.json").exists(),
		"Summary.json must not be emitted"
	);

	let Module =
		std::fs::read_to_string(Out.join("Module.rs")).expect("module");

	assert!(
		!Squash(&Module).contains("pubmodRoute;"),
		"Route must not be indexed: {Module}"
	);

	drop(Root);
}

/// Proves a `ProductTile` route row whose status is not `Valid` is refused
/// before any write.
#[test]
fn Fn_Refuses_Invalid_Product_Route_Before_Writing() {
	let Routes = vec![Route_Row(
		"R9",
		"Route",
		"Gate",
		"ProductTile",
		"product route with gate status",
		"fixture",
	)];

	let (Root, Mountain, WaterDir) =
		Setup(&["VSCodeAPI/window/showInformationMessage"], Some(&Routes));

	let Error = Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(
		Error.contains("RouteState_Invalid:route_product_invalid:R9"),
		"unexpected error: {Error}"
	);

	assert!(
		!Generated(&Mountain).exists(),
		"nothing must be written when a product route is invalid"
	);

	drop(Root);
}

/// Proves malformed route rows and a non-array `routes` section are refused
/// by `Route::Read`.
#[test]
fn Read_Refuses_Malformed_Route_Section() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path();

	let Base = json!({
		"schema": "RouteState/0.0.1",
		"states": { "ProductTile": [] },
		"surfaces": [],
	});

	let Cases:Vec<(Value, &str)> = vec![
		(
			json!({
				"schema": "RouteState/0.0.1",
				"states": { "ProductTile": [] },
				"surfaces": [],
				"routes": "not-an-array",
			}),
			"RouteState_Invalid:routes",
		),
		(
			json!({
				"schema": "RouteState/0.0.1",
				"states": { "ProductTile": [] },
				"surfaces": [],
				"routes": [{
					"ID": "R1",
					"Kind": "Route",
					"Status": "Valid",
					"State": "ProductTile",
					"Evidence": "fixture",
				}],
			}),
			"RouteState_Invalid:route:0:Reason",
		),
		(
			json!({
				"schema": "RouteState/0.0.1",
				"states": { "ProductTile": [] },
				"surfaces": [],
				"routes": [{
					"ID": "R1",
					"Kind": "Unknown",
					"Status": "Valid",
					"State": "ProductTile",
					"Reason": "fixture",
					"Evidence": "fixture",
				}],
			}),
			"RouteState_Invalid:route_kind:R1:Unknown",
		),
	];

	for (Document, Expected) in Cases {
		std::fs::write(
			Dir.join("RouteState.json"),
			serde_json::to_string_pretty(&Document).expect("json"),
		)
		.expect("write ledger");

		let Error = match Route::Read(Dir) {
			Err(Error) => Error,

			Ok(_) => panic!("must refuse"),
		};

		assert!(Error.contains(Expected), "expected {Expected} in {Error}");
	}

	std::fs::write(
		Dir.join("RouteState.json"),
		serde_json::to_string_pretty(&Base).expect("json"),
	)
	.expect("write base ledger");

	let Selection = Route::Read(Dir).expect("empty routes");

	assert!(Selection.Rows.is_empty());

	assert_eq!(Selection.Total, 0);

	drop(Root);
}

/// Proves a `routes` section with no product/valid rows is refused before
/// writing.
#[test]
fn Fn_Refuses_Route_Section_Without_Product_Rows() {
	let Routes = vec![Route_Row(
		"R4",
		"Route",
		"Gate",
		"Classified",
		"gate route only",
		"fixture",
	)];

	let (Root, Mountain, WaterDir) =
		Setup(&["VSCodeAPI/window/showInformationMessage"], Some(&Routes));

	let Error = Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(
		Error.contains("Emit refused: No_Valid_Route_Rows"),
		"unexpected error: {Error}"
	);

	assert!(
		!Generated(&Mountain).exists(),
		"nothing must be written without a product route row"
	);

	drop(Root);
}

/// Proves `Route.rs` bytes and digest are deterministic across route input
/// order and change when route evidence changes.
#[test]
fn Fn_Route_Table_Is_Deterministic_Across_Order_And_Evidence() {
	let Surface = "VSCodeAPI/window/showInformationMessage";

	let Routes = Fixture_Routes();

	let mut Reversed = Routes.clone();

	Reversed.reverse();

	let (Root_One, Mountain_One, Water_One) = Setup(&[Surface], Some(&Routes));

	let (Root_Two, Mountain_Two, Water_Two) =
		Setup(&[Surface], Some(&Reversed));

	assert_eq!(Emit::Fn(&Mountain_One, &Water_One).expect("emit one"), 6);

	assert_eq!(Emit::Fn(&Mountain_Two, &Water_Two).expect("emit two"), 6);

	let One =
		std::fs::read_to_string(Generated(&Mountain_One).join("Route.rs"))
			.expect("one route");

	assert_eq!(
		One,
		std::fs::read_to_string(Generated(&Mountain_Two).join("Route.rs"))
			.expect("two route"),
		"Route.rs must be deterministic across route row order"
	);

	let Before = Named_Digest(&One, "DIGEST");

	let mut Changed = Fixture_Routes();

	Changed[0]["Evidence"] = json!("Route-Matrix-2026-12-18.md §2 R2 updated");

	let (Root_Three, Mountain_Three, Water_Three) =
		Setup(&[Surface], Some(&Changed));

	Emit::Fn(&Mountain_Three, &Water_Three).expect("emit three");

	assert_ne!(
		Before,
		Named_Digest(
			&std::fs::read_to_string(
				Generated(&Mountain_Three).join("Route.rs")
			)
			.expect("three route"),
			"DIGEST"
		),
		"evidence change must change the route digest"
	);

	drop(Root_One);

	drop(Root_Two);

	drop(Root_Three);
}
