//! # Emit::Test::Emit::Tree::Fn_Manifest_Cleans_Stale_And_Keeps_Manual_Files: Checks manifest-driven stale cleanup and preservation of manual files
//!
//! ## Contract
//!
//! - Leaf `Emit::Tree::Fn_Manifest_Cleans_Stale_And_Keeps_Manual_Files` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks manifest-driven stale cleanup and preservation of manual files.
#[test]
fn Fn() {
	let First = "VSCodeAPI/window/showInformationMessage";

	let Second = "VSCodeAPI/window/showWarningMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[crate::Support::Fixture::Row::Fn(First, "exact")],
		Some(&[First, Second]),
	);

	let Overlay = WaterDir.join("Generated").join("Water");

	std::fs::create_dir_all(&Overlay).expect("create overlay dir");

	std::fs::write(Overlay.join("Overlay.md"), "overlay")
		.expect("write overlay");

	assert_eq!(
		Emit::Emit::Fn(&Mountain, &WaterDir).expect("first emit"),
		6,
		"surfaces + contract + module + matrix + surface + overlay"
	);

	let Out = crate::Support::Override::Generated::Fn(&Mountain);

	assert!(Out.join("Surfaces.rs").is_file());

	assert!(Out.join(format!("{First}.rs")).is_file());

	assert!(Out.join("Overlay.md").is_file());

	assert!(
		!Out.join(".Water_Emit.json").exists(),
		"typed emit state must not write a JSON manifest"
	);

	std::fs::write(Out.join("Manual.rs"), "// manual fixture")
		.expect("write manual file");

	std::fs::remove_file(Overlay.join("Overlay.md")).expect("remove overlay");

	crate::Support::Fixture::Write_Map::Fn(
		&WaterDir,
		&[crate::Support::Fixture::Row::Fn(Second, "exact")],
	);

	assert_eq!(
		Emit::Emit::Fn(&Mountain, &WaterDir).expect("second emit"),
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

	let Files = crate::Support::State::Files(Root.path(), "Mountain");

	assert!(Files.iter().any(|Each| Each == "Surfaces.rs"), "{Files:?}");

	assert!(Files.iter().any(|Each| Each == "Contract.rs"), "{Files:?}");

	assert!(
		Files.iter().any(|Each| Each == &format!("{Second}.rs")),
		"{Files:?}"
	);

	assert!(
		!Files.iter().any(|Each| Each == &format!("{First}.rs")),
		"{Files:?}"
	);

	assert!(!Files.iter().any(|Each| Each == "Overlay.md"), "{Files:?}");

	let Surfaces =
		std::fs::read_to_string(Out.join("Surfaces.rs")).expect("surfaces");

	assert!(Surfaces.contains(Second), "table must update to new surface");

	assert!(!Surfaces.contains(First), "old surface must leave the table");

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use Emit::Write;
