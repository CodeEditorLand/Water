//! # Emit::Test::Vine::Fn_Emits_Vine_Proto_From_RPC_Rows: Checks Vine's generated `Water.proto` carries one `ExtHostRPC` method per `ExtHostRPC/<Shape>` row, sorted, deterministi
//!
//! ## Contract
//!
//! - Leaf `Vine::Fn_Emits_Vine_Proto_From_RPC_Rows` of `Emit::Test`; the parent
//!   router contract applies.

/// Checks Vine's generated `Water.proto` carries one `ExtHostRPC` method per
/// `ExtHostRPC/<Shape>` row, sorted, deterministic, and valid proto3.
#[test]
fn Fn() {

	let Main = "ExtHostRPC/MainThreadCommandsShape";

	let Host = "ExtHostRPC/ExtHostCommandsShape";

	let Interface = "ExtHostRPC/IExtHostEditorTabsShape";

	let API = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[
			crate::Support::Fixture::Row::Fn(API, "exact"),

			crate::Support::Fixture::Row::Fn(Main, "exact"),

			crate::Support::Fixture::Row::Fn(Host, "exact"),

			crate::Support::Fixture::Row::Fn(Interface, "exact"),
		],

		Some(&[API, Main, Host, Interface]),
	);

	let Vine = Root.path().join("Element").join("Vine");

	std::fs::create_dir_all(Vine.join("Configuration/Source"))
		.expect("create Vine");

	Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit");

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

	let VineRPCFlat = crate::Support::Text::Squash::Fn(&VineRPC);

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
			VineRPCFlat.contains(&crate::Support::Text::Squash::Fn(&format!(
				"Shape:\"{Shape}\""
			))),

			"handler row missing for {Shape}: {VineRPC}"
		);
	}

	// Re-running with reordered rows stays byte-identical.
	crate::Support::Fixture::Write_Map::Fn(
		&WaterDir,

		&[
			crate::Support::Fixture::Row::Fn(Host, "exact"),

			crate::Support::Fixture::Row::Fn(Interface, "exact"),

			crate::Support::Fixture::Row::Fn(Main, "exact"),

			crate::Support::Fixture::Row::Fn(API, "exact"),
		],
	);

	Emit::Emit::Fn(&Mountain, &WaterDir).expect("re-emit");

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

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
