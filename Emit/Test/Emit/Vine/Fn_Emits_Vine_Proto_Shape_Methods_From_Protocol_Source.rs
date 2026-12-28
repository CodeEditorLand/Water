//! # Emit::Test::Vine::Fn_Emits_Vine_Proto_Shape_Methods_From_Protocol_Source: Checks Vine's generated `Water.proto` derives per-shape `$` methods from `extHost.protocol.ts` and keeps zero-method sha
//!
//! ## Contract
//!
//! - Leaf `Vine::Fn_Emits_Vine_Proto_Shape_Methods_From_Protocol_Source` of
//!   `Emit::Test`; the parent router contract applies.

/// Checks Vine's generated `Water.proto` derives per-shape `$` methods from
/// `extHost.protocol.ts` and keeps zero-method shapes at shape level only.
#[test]
fn Fn() {

	let Main = "ExtHostRPC/MainThreadCommandsShape";

	let Host = "ExtHostRPC/ExtHostCommandsShape";

	let Theming = "ExtHostRPC/MainThreadThemingShape";

	let API = "VSCodeAPI/window/showInformationMessage";

	let (Root, Mountain, WaterDir) = crate::Support::Fixture::Setup::Fn(
		&[
			crate::Support::Fixture::Row::Fn(API, "exact"),

			crate::Support::Fixture::Row::Fn(Main, "exact"),

			crate::Support::Fixture::Row::Fn(Host, "exact"),

			crate::Support::Fixture::Row::Fn(Theming, "exact"),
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

	Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit");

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
	crate::Support::Fixture::Write_Map::Fn(
		&WaterDir,

		&[
			crate::Support::Fixture::Row::Fn(Theming, "exact"),

			crate::Support::Fixture::Row::Fn(Host, "exact"),

			crate::Support::Fixture::Row::Fn(Main, "exact"),

			crate::Support::Fixture::Row::Fn(API, "exact"),
		],
	);

	Emit::Emit::Fn(&Mountain, &WaterDir).expect("re-emit");

	assert_eq!(
		std::fs::read_to_string(&ProtoPath).expect("proto again"),

		Proto,

		"Vine Water.proto with source methods must be deterministic"
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
