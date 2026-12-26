//! # Emit::Test::Route::Fn_Emits_Route_Table_And_Module_Index: Proves `Emit::Fn` emits a sorted product route table, invariant list, counts, digest, lookup and module index that compi
//!
//! ## Contract
//!
//! - Leaf `Route::Fn_Emits_Route_Table_And_Module_Index` of `Emit::Test`; the
//!   parent router contract applies.

/// Proves `Emit::Fn` emits a sorted product route table, invariant list,
/// counts, digest, lookup and module index that compile.
#[test]
fn Fn() {

	let Routes = crate::Support::Fixture::Fixture_Routes::Fn();

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&["VSCodeAPI/window/showInformationMessage"],

		Some(&Routes),
	);

	assert_eq!(
		Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit"),

		6,

		"1 surface + contract + module + matrix + route + surfaces"
	);

	let Out = crate::Support::Text::Generated::Fn(&Mountain);

	let RoutePath = Out.join("Route.rs");

	assert!(RoutePath.is_file(), "Route.rs must be emitted");

	let SummaryPath = WaterDir.join("Summary.json");

	assert!(SummaryPath.is_file(), "Summary.json must be emitted");

	let Summary:Value = serde_json::from_str(
		&std::fs::read_to_string(&SummaryPath).expect("read summary"),
	)
	.expect("Summary.json parses");

	let Selection = Route::Read::Fn(&WaterDir).expect("read routes");

	let Artifacts = Emit::Summary::Reverse_Artifacts::Fn(&WaterDir);

	assert_eq!(
		Artifacts,

		crate::Support::Text::Checked_Artifacts::Fn(),

		"reverse artifact list must come from the reverse pass output"
	);

	assert_eq!(Summary, Emit::Summary::Document::Fn(&Selection, &Artifacts));

	assert_eq!(
		Summary["reverse"]["artifacts"],

		crate::Support::Text::Checked_Summary::Fn()["reverse"]["artifacts"],

		"emitted reverse artifacts must keep the 7 checked-in paths"
	);

	assert_eq!(
		Summary["route"]["counts"]["total"].as_u64(),

		Some(Selection.Total as u64)
	);

	let Text = std::fs::read_to_string(&RoutePath).expect("read route");

	crate::Support::Text::Parse::Fn("Route.rs", &Text);

	let Flat = crate::Support::Text::Squash::Fn(&Text);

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
		Flat.contains(&crate::Support::Text::Squash::Fn(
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
		Flat.contains(&crate::Support::Text::Squash::Fn(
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
		Flat.contains(&crate::Support::Text::Squash::Fn(
			"Row{ID:\"Profile/debug\",Kind:\"Profile\",Route:\"Profile/debug\",\
			 Shell:\"Tauri\",Workbench:\"Static\",ExtensionHost:\"CocoonNode\",\
			 Transport:\"TauriIPC\",Compile:\"Static\",Status:\"Valid\",\
			 State:\"DriverCandidate\",Reason:\"profile maps Sidecar\",\
			 Evidence:\"Route-Matrix-2026-12-18.md §5\",}"
		)),

		"{Text}"
	);

	assert!(
		Flat.contains(&crate::Support::Text::Squash::Fn(
			"Row{ID:\"Overlay/Bundled\",Kind:\"Overlay\",Route:\"Overlay/Bundled\",\
			 Shell:\"Tauri\",Workbench:\"Static\",ExtensionHost:\"CocoonNode\",\
			 Transport:\"TauriIPC\",Compile:\"Static\",Status:\"Valid\",\
			 State:\"DriverCandidate\",Reason:\"overlay maps Bundled\",\
			 Evidence:\"Variants-2026-12-18.md §6\",}"
		)),

		"{Text}"
	);

	assert!(
		!Flat.contains(&crate::Support::Text::Squash::Fn("Row{ID:\"R4\"")),

		"gate route must not enter the product table: {Text}"
	);

	assert!(
		!Flat.contains(&crate::Support::Text::Squash::Fn(
			"Row{ID:\"Combination/Electron"
		)),

		"invalid combination must not enter the product table: {Text}"
	);

	assert!(
		Flat.contains(&crate::Support::Text::Squash::Fn(
			"\"Invalid_Route: Shell=Electron: Workbench=Static cannot use \
			 Shell=Electron\""
		)),

		"invalid combination reason must be preserved in INVARIANTS: {Text}"
	);

	let CombinationAt = Flat
		.find(&crate::Support::Text::Squash::Fn("Row{ID:\"Combination/Tauri"))
		.expect("combination row");

	let OverlayAt = Flat
		.find(&crate::Support::Text::Squash::Fn("Row{ID:\"Overlay/Bundled\""))
		.expect("overlay row");

	let ProfileAt = Flat
		.find(&crate::Support::Text::Squash::Fn("Row{ID:\"Profile/debug\""))
		.expect("profile row");

	assert!(
		CombinationAt < OverlayAt
			&& OverlayAt < ProfileAt
			&& ProfileAt
				< Flat
					.find(&crate::Support::Text::Squash::Fn("Row{ID:\"R2\""))
					.expect("route row"),

		"route rows must be sorted by ID: {Text}"
	);

	let _Digest = crate::Support::Text::Named_Digest::Fn(&Text, "DIGEST");

	let Module =
		std::fs::read_to_string(Out.join("Module.rs")).expect("module");

	let ModuleFlat = crate::Support::Text::Squash::Fn(&Module);

	assert!(
		ModuleFlat.contains(&crate::Support::Text::Squash::Fn(
			"#[path = \"Route.rs\"]"
		)),

		"{Module}"
	);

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

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Emit::Route;
