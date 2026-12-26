//! # Emit::Test::Vine::Fn_Emits_Vine_RPC_Tree_From_Same_Rows: Checks the sibling Vine generated RPC tree is written from the same rows and digest, is deterministic, and compiles stan
//!
//! ## Contract
//!
//! - Leaf `Vine::Fn_Emits_Vine_RPC_Tree_From_Same_Rows` of `Emit::Test`; the
//!   parent router contract applies.

/// Checks the sibling Vine generated RPC tree is written from the same rows
/// and digest, is deterministic, and compiles standalone.
#[test]
fn Fn() {

	let Main = "ExtHostRPC/MainThreadCommandsShape";

	let Host = "ExtHostRPC/ExtHostCommandsShape";

	let API = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[
			crate::Support::Fixture::Row::Fn(API, "exact"),

			crate::Support::Fixture::Row::Fn(Main, "exact"),

			crate::Support::Fixture::Row::Fn(Host, "exact"),
		],

		Some(&[API, Main, Host]),
	);

	let Vine = Root.path().join("Element").join("Vine");

	std::fs::create_dir_all(Vine.join("Configuration/Source"))
		.expect("create Vine");

	assert_eq!(
		Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit"),

		11,

		"4 generated files + 3 surfaces + rpc + 3 vine files"
	);

	let VineOut = Vine.join("Configuration").join("Generated");

	let VineRPCPath = VineOut.join("RPC.rs");

	let VineModulePath = VineOut.join("Module.rs");

	assert!(VineRPCPath.is_file(), "Vine RPC.rs must be emitted");

	assert!(VineModulePath.is_file(), "Vine Module.rs must be emitted");

	let VineRPC = std::fs::read_to_string(&VineRPCPath).expect("read vine rpc");

	crate::Support::Text::Parse::Fn("Vine/RPC.rs", &VineRPC);

	assert!(VineRPC.contains("//! # Vine::Generated::RPC"), "{VineRPC}");

	assert!(
		!VineRPC.contains("```"),

		"fence leaked into Vine RPC.rs: {VineRPC}"
	);

	let VineModule =
		std::fs::read_to_string(&VineModulePath).expect("read vine module");

	crate::Support::Text::Parse::Fn("Vine/Module.rs", &VineModule);

	assert!(
		VineModule.contains("//! # Vine::Generated::Module"),

		"{VineModule}"
	);

	let ModuleFlat = crate::Support::Text::Squash::Fn(&VineModule);

	assert!(
		ModuleFlat.contains(&crate::Support::Text::Squash::Fn(
			"#[path = \"RPC.rs\"]"
		)),

		"{VineModule}"
	);

	assert!(ModuleFlat.contains("pubmodRPC;"), "{VineModule}");

	let MountainRPC = std::fs::read_to_string(
		crate::Support::Override::Generated::Fn(&Mountain).join("RPC.rs"),
	)
	.expect("read mountain rpc");

	assert_eq!(
		crate::Support::Text::Digest_Of::Fn(&MountainRPC),

		crate::Support::Text::Digest_Of::Fn(&VineRPC),

		"Vine and Mountain must share the RPC row digest"
	);

	let MountainFlat = crate::Support::Text::Squash::Fn(&MountainRPC);

	let VineFlat = crate::Support::Text::Squash::Fn(&VineRPC);

	for Surface in [Main, Host] {
		let Needle = crate::Support::Text::Squash::Fn(&format!(
			"Handler{{Surface:\"{Surface}\""
		));

		assert!(MountainFlat.contains(&Needle), "{MountainRPC}");

		assert!(VineFlat.contains(&Needle), "{VineRPC}");
	}

	assert!(
		!VineFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Handler{{Surface:\"{API}\""
		))),

		"Vine RPC.rs must carry only ExtHostRPC rows: {VineRPC}"
	);

	// Re-running with reordered rows stays byte-identical.
	crate::Support::Fixture::Write_Map::Fn(
		&WaterDir,

		&[
			crate::Support::Fixture::Row::Fn(Host, "exact"),

			crate::Support::Fixture::Row::Fn(Main, "exact"),

			crate::Support::Fixture::Row::Fn(API, "exact"),
		],
	);

	Emit::Emit::Fn(&Mountain, &WaterDir).expect("re-emit");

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

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
