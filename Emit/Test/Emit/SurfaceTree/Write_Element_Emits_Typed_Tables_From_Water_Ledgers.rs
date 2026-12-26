//! # Emit::Test::SurfaceTree::Write_Element_Emits_Typed_Tables_From_Water_Ledgers: Checks the explicit `SurfaceTree::Write_Element::Fn` tree carries the typed policy, shortcut, UI and protocol tables from Wa
//!
//! ## Contract
//!
//! - Leaf `SurfaceTree::Write_Element_Emits_Typed_Tables_From_Water_Ledgers` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks the explicit `SurfaceTree::Write_Element::Fn` tree carries the typed
/// policy, shortcut, UI and protocol tables from Water's ledger artifacts,
/// keeps `SurfaceTable.ts` byte-identical, exports every module and is
/// deterministic.
#[test]
fn Fn() {

	let First = "VSCodeAPI/window/showInformationMessage";

	let Second = "VSCodeAPI/window/showWarningMessage";

	let (Root, _Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[
			crate::Support::Fixture::Row::Fn(First, "exact"),

			crate::Support::Fixture::Row::Fn(Second, "exact"),
		],

		Some(&[First, Second]),
	);

	let Wind = Root.path().join("Element/Wind");

	std::fs::create_dir_all(Wind.join("Configuration/Source"))
		.expect("create Wind");

	std::fs::write(WaterDir.join("SurfaceTable.json"), &format!(
		r#"{{"surfaces":[{{"declared":true,"id":"{First}","kind":"callable","name":"showInformationMessage","namespace":"VSCodeAPI/window","observed":true,"surface":"{First}"}},{{"declared":true,"id":"{Second}","kind":"callable","name":"showWarningMessage","namespace":"VSCodeAPI/window","observed":true,"surface":"{Second}"}}]}}"#
	))
		.expect("write surface table");

	Emit::SurfaceTree::Write_Element::Fn(&Wind, &WaterDir, "Wind")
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

	crate::Support::Override::Write_Shortcuts::Fn(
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

	crate::Support::Override::Write_Protocol::Fn(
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

	Emit::SurfaceTree::Write_Element::Fn(&Wind, &WaterDir, "Wind")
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

	Emit::SurfaceTree::Write_Element::Fn(&Wind, &WaterDir, "Wind")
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

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
