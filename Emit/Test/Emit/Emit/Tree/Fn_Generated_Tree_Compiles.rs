//! # Emit::Test::Emit::Tree::Fn_Generated_Tree_Compiles: Checks that the emitted tree compiles with `rustc --edition 2024`
//!
//! ## Contract
//!
//! - Leaf `Emit::Tree::Fn_Generated_Tree_Compiles` of `Emit::Test`; the parent
//!   router contract applies.

/// Checks that the emitted tree compiles with `rustc --edition 2024`.
#[test]
fn Fn() {

	let A = "VSCodeAPI/window/showInformationMessage";

	let B = "VSCodeAPI/window/showWarningMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[
			crate::Support::Fixture::Row::Fn(B, "exact"),

			crate::Support::Fixture::Row::Fn(A, "exact"),
		],

		Some(&[A, B]),
	);

	std::fs::create_dir_all(&crate::Support::Override::Override_Root::Fn(
		&WaterDir,
	))
	.expect("create override root");

	crate::Support::Override::Write_Overrides::Fn(
		&WaterDir,

		&format!(
			"pub const OVERRIDES:&[Row] = &[Row {{ Surface: \"{A}\", \
			 Provider: \"Native\", State: \"Override\" }}];"
		),
	);

	Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit");

	let Out = crate::Support::Override::Generated::Fn(&Mountain);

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

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
