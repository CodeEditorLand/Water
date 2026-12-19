//! # WaterEmit::Test::Emit: schema naming gate, manifest cleanup, determinism
//!
//! ## What this is
//!
//! Fixture-based tests for the Emit generator: the naming gate refuses map
//! rows whose candidate is absent from `dictionary.json` before writing,
//! manifest-based cleanup removes stale generated files while preserving
//! non-manifest files, and output is deterministic across runs/orderings.
//!
//! ## What it refuses
//!
//! - Any emitted non-schema surface, stale file left behind, deleted manual
//!   file, or nondeterministic output: the test fails.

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
use WaterEmit::Emit;

fn Row(Candidate:&str, Match:&str) -> String {
	format!(
		"{{\"candidate\":\"{Candidate}\",\"file\":\"{Candidate}.rs\",\
		 \"manual\":\"{Candidate}\",\"match\":\"{Match}\",\"score\":1,\
		 \"surface\":\"{Candidate}\",\"tile\":\"Mountain/{Candidate}\"}}"
	)
}

fn Write_Map(WaterDir:&Path, Rows:&[String]) {
	let Body = format!(
		"{{\"files\":[{}],\"route\":\"Mountain\"}}",
		Rows.join(",")
	);

	std::fs::write(WaterDir.join("maps/Mountain.json"), Body)
		.expect("write map");
}

fn Setup(Rows:&[String], Dictionary:Option<&[&str]>) -> (TempDir, PathBuf, PathBuf) {
	let Root = tempfile::tempdir().expect("temp dir");

	let Mountain = Root.path().join("Element/Mountain");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(Mountain.join("Configuration/Source"))
		.expect("create Mountain");

	std::fs::create_dir_all(WaterDir.join("maps")).expect("create maps");

	Write_Map(&WaterDir, Rows);

	if let Some(Surfaces) = Dictionary {
		let List = Surfaces
			.iter()
			.map(|Item| format!("\"{Item}\""))
			.collect::<Vec<_>>()
			.join(",");

		std::fs::write(
			WaterDir.join("dictionary.json"),
			format!("{{\"surfaces\":[{List}]}}"),
		)
		.expect("write dictionary");
	}

	(Root, Mountain, WaterDir)
}

fn Generated(Mountain:&Path) -> PathBuf {
	Mountain.join("Configuration").join("Generated")
}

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

#[test]
fn Fn_Refuses_Non_Schema_Declared_Surface() {
	let (Root, Mountain, WaterDir) = Setup(
		&[Row("VSCodeAPI/languages/registerHoverProvider", "exact")],
		Some(&["VSCodeAPI/languages/registerHoverProvider"]),
	);

	let MapPath = WaterDir.join("maps/Mountain.json");

	let Text = std::fs::read_to_string(&MapPath).expect("read map");

	let Patched = Text.replace(
		"\"surface\":\"VSCodeAPI/languages/registerHoverProvider\"",
		"\"surface\":\"BogusSurface\"",
	);

	std::fs::write(&MapPath, Patched).expect("write map");

	let Error = Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert!(
		Error.contains("Non_Schema_Surface:BogusSurface"),
		"unexpected error: {Error}"
	);

	assert!(!Generated(&Mountain).exists());

	drop(Root);
}

#[test]
fn Fn_Refuses_Missing_Dictionary() {
	let (Root, Mountain, WaterDir) =
		Setup(&[Row("VSCodeAPI/window/showInformationMessage", "exact")], None);

	let Error = Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert_eq!(Error, "Dictionary_Missing");

	assert!(!Generated(&Mountain).exists());

	drop(Root);
}

#[test]
fn Fn_Refuses_Empty_Dictionary() {
	let (Root, Mountain, WaterDir) = Setup(
		&[Row("VSCodeAPI/window/showInformationMessage", "exact")],
		Some(&[]),
	);

	let Error = Emit::Fn(&Mountain, &WaterDir).expect_err("must refuse");

	assert_eq!(Error, "Dictionary_Missing");

	assert!(!Generated(&Mountain).exists());

	drop(Root);
}

#[test]
fn Fn_Manifest_Cleans_Stale_And_Keeps_Manual_Files() {
	let First = "VSCodeAPI/window/showInformationMessage";

	let Second = "VSCodeAPI/window/showWarningMessage";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(First, "exact")], Some(&[First, Second]));

	let Overlay = WaterDir.join("Generated").join("Water");

	std::fs::create_dir_all(&Overlay).expect("create overlay dir");

	std::fs::write(Overlay.join("Overlay.txt"), "overlay").expect("write overlay");

	let Count = Emit::Fn(&Mountain, &WaterDir).expect("first emit");

	assert_eq!(Count, 3, "surface + contract + overlay");

	let Out = Generated(&Mountain);

	assert!(Out.join(format!("{First}.rs")).is_file());

	assert!(Out.join("Overlay.txt").is_file());

	assert!(Out.join(".Water_Emit.json").is_file());

	std::fs::write(Out.join("Manual.rs"), "// manual fixture")
		.expect("write manual file");

	std::fs::remove_file(Overlay.join("Overlay.txt")).expect("remove overlay");

	Write_Map(&WaterDir, &[Row(Second, "exact")]);

	let Count = Emit::Fn(&Mountain, &WaterDir).expect("second emit");

	assert_eq!(Count, 2, "surface + contract");

	assert!(
		!Out.join(format!("{First}.rs")).exists(),
		"stale surface must be deleted"
	);

	assert!(
		!Out.join("Overlay.txt").exists(),
		"stale copied overlay must be deleted"
	);

	assert!(Out.join(format!("{Second}.rs")).is_file());

	assert!(
		Out.join("Manual.rs").is_file(),
		"non-manifest file must be preserved"
	);

	let Manifest = std::fs::read_to_string(Out.join(".Water_Emit.json"))
		.expect("read manifest");

	assert!(Manifest.contains(&format!("{Second}.rs")));

	assert!(!Manifest.contains(&format!("{First}.rs")));

	drop(Root);
}

#[test]
fn Fn_Output_Is_Deterministic() {
	let A = "VSCodeAPI/window/showInformationMessage";

	let B = "VSCodeAPI/window/showWarningMessage";

	let (RootOne, MountainOne, WaterOne) =
		Setup(&[Row(B, "exact"), Row(A, "exact")], Some(&[A, B]));

	let (RootTwo, MountainTwo, WaterTwo) =
		Setup(&[Row(A, "exact"), Row(B, "exact")], Some(&[A, B]));

	assert_eq!(Emit::Fn(&MountainOne, &WaterOne).expect("emit one"), 3);

	assert_eq!(Emit::Fn(&MountainTwo, &WaterTwo).expect("emit two"), 3);

	let OutOne = Generated(&MountainOne);

	let OutTwo = Generated(&MountainTwo);

	for Name in ["Contract.rs", "Module.rs", "Matrix.rs", "A.rs", "B.rs"] {
		let Name = if Name == "A.rs" {
			format!("{A}.rs")
		} else if Name == "B.rs" {
			format!("{B}.rs")
		} else {
			Name.to_string()
		};

		let One = std::fs::read_to_string(OutOne.join(&Name)).expect("one");

		let Two = std::fs::read_to_string(OutTwo.join(&Name)).expect("two");

		assert_eq!(One, Two, "nondeterministic output for {Name}");
	}

	let ManifestOne =
		std::fs::read_to_string(OutOne.join(".Water_Emit.json")).expect("m1");

	let ManifestTwo =
		std::fs::read_to_string(OutTwo.join(".Water_Emit.json")).expect("m2");

	assert_eq!(ManifestOne, ManifestTwo, "nondeterministic manifest");

	// Re-running with reordered rows in the same directory stays identical.
	let ModuleBefore =
		std::fs::read_to_string(OutOne.join("Module.rs")).expect("module");

	let MatrixBefore =
		std::fs::read_to_string(OutOne.join("Matrix.rs")).expect("matrix");

	Write_Map(&WaterOne, &[Row(B, "exact"), Row(A, "exact")]);

	Emit::Fn(&MountainOne, &WaterOne).expect("re-emit");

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

#[test]
fn Fn_Emits_Contract_Registry_And_Default_Impls() {
	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(Surface, "exact")], Some(&[Surface]));

	let Count = Emit::Fn(&Mountain, &WaterDir).expect("emit");

	assert_eq!(Count, 2, "surface + contract");

	let Out = Generated(&Mountain);

	let Contract =
		std::fs::read_to_string(Out.join("Contract.rs")).expect("contract");

	assert!(Contract.contains("pub trait Surface"), "{Contract}");

	assert!(Contract.contains("const TILE:&'static str"), "{Contract}");

	assert!(Contract.contains("const SURFACE:&'static str"), "{Contract}");

	assert!(Contract.contains("fn Handle(&self, Args:&str)"), "{Contract}");

	assert!(Contract.contains("pub struct Registry;"), "{Contract}");

	assert!(
		Contract.contains("pub const TABLE:&'static [(&'static str,"),
		"{Contract}"
	);

	assert!(
		Contract.contains(&format!(
			"\"{Surface}\" => super::VSCodeAPI_window_showInformationMessage::\
			 Default.Handle(Args)"
		)),
		"{Contract}"
	);

	let Default =
		std::fs::read_to_string(Out.join(format!("{Surface}.rs")))
			.expect("default");

	assert!(Default.contains("pub struct Default;"), "{Default}");

	assert!(Default.contains("impl Surface for Default"), "{Default}");

	assert!(
		Default.contains("Err(format!(\"Passthrough:{}\", self::SURFACE))"),
		"{Default}"
	);

	assert!(Default.contains("use super::Contract::Surface;"), "{Default}");

	assert!(Default.contains("pub const TILE:&str"), "{Default}");

	assert!(Default.contains("pub const SURFACE:&str"), "{Default}");

	assert!(Default.contains("pub const MATCH:&str"), "{Default}");

	let Module =
		std::fs::read_to_string(Out.join("Module.rs")).expect("module");

	assert!(Module.contains("#[path = \"Contract.rs\"]"), "{Module}");

	assert!(Module.contains("pub mod Contract;"), "{Module}");

	for Name in ["Contract.rs", "Module.rs", "Matrix.rs", &format!("{Surface}.rs")]
	{
		let Text = std::fs::read_to_string(Out.join(Name)).expect("read");

		syn::parse_file(&Text).unwrap_or_else(|Error| {
			panic!("emitted {Name} does not parse: {Error}")
		});
	}

	drop(Root);
}

#[test]
fn Fn_Emits_Override_Readme_Example() {
	let Surface = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) =
		Setup(&[Row(Surface, "exact")], Some(&[Surface]));

	let OverrideRoot = WaterDir.join("Override").join("Water");

	std::fs::create_dir_all(&OverrideRoot).expect("create override root");

	std::fs::write(
		OverrideRoot.join(format!("{Surface}.rs")),
		format!(
			"pub const TILE:&str = \"Mountain/{Surface}\";\n\
			 pub const SURFACE:&str = \"{Surface}\";\n\
			 pub const MATCH:&str = \"exact\";\n"
		),
	)
	.expect("write override");

	Emit::Fn(&Mountain, &WaterDir).expect("emit");

	let Readme = OverrideRoot.join("README.md");

	assert!(Readme.is_file(), "override README must be emitted");

	let Text = std::fs::read_to_string(&Readme).expect("read readme");

	assert!(Text.contains("impl Surface for Override"), "{Text}");

	assert!(Text.contains("use crate::Generated::Contract::Surface;"), "{Text}");

	let OverrideOut = Mountain.join("Configuration").join("Override");

	assert!(
		OverrideOut.join(format!("{Surface}.rs")).is_file(),
		"override file must be copied"
	);

	assert!(
		!OverrideOut.join("README.md").exists(),
		"README is docs, not a copied override"
	);

	drop(Root);
}
