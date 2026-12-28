//! # Emit::Test::RPC::Fn_Emits_Mountain_RPC_Handler_Rows: Checks Mountain's generated `RPC.rs` handler rows, sorting, digest, module index and standalone compilation
//!
//! ## Contract
//!
//! - Leaf `RPC::Fn_Emits_Mountain_RPC_Handler_Rows` of `Emit::Test`; the parent
//!   router contract applies.

/// Checks Mountain's generated `RPC.rs` handler rows, sorting, digest, module
/// index and standalone compilation.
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

	assert_eq!(
		Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit"),

		9,

		"4 surfaces + contract + module + matrix + rpc"
	);

	let Out = crate::Support::Override::Generated::Fn(&Mountain);

	let RPCPath = Out.join("RPC.rs");

	assert!(RPCPath.is_file(), "RPC.rs must be emitted");

	let Text = std::fs::read_to_string(&RPCPath).expect("read rpc");

	crate::Support::Text::Parse::Fn("RPC.rs", &Text);

	assert!(Text.contains("//! # Generated::RPC"), "{Text}");

	assert!(!Text.contains("```"), "fence leaked into RPC.rs: {Text}");

	let Flat = crate::Support::Text::Squash::Fn(&Text);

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
		Flat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Handler{{Surface:\"{Main}\",Shape:\"MainThreadCommandsShape\",\
			 Side:\"MainThread\",Tile:\"Mountain/{Main}\",Match:\"exact\",\
			 Provider:\"Passthrough\",State:\"ProductTile\",}}"
		))),

		"{Text}"
	);

	assert!(
		Flat.contains(&crate::Support::Text::Squash::Fn(&format!(
			concat!(
				"Handler{{Surface:\"{Host}\",Shape:\"ExtHostCommandsShape\",",

				"Side:\"ExtHost\""
			),

			Host = Host
		))),

		"{Text}"
	);

	assert!(
		Flat.contains(&crate::Support::Text::Squash::Fn(&format!(
			concat!(
				"Handler{{Surface:\"{Interface}\",Shape:\"IExtHostEditorTabsShape\",",

				"Side:\"ExtHost\""
			),

			Interface = Interface
		))),

		"{Text}"
	);

	assert!(
		!Flat.contains(&crate::Support::Text::Squash::Fn(&format!(
			"Handler{{Surface:\"{API}\""
		))),

		"non-RPC surface must not appear in RPC.rs: {Text}"
	);

	let HostAt = Flat
		.find(&crate::Support::Text::Squash::Fn(&format!(
			"Handler{{Surface:\"{Host}\""
		)))
		.expect("host row");

	let InterfaceAt = Flat
		.find(&crate::Support::Text::Squash::Fn(&format!(
			"Handler{{Surface:\"{Interface}\""
		)))
		.expect("interface row");

	assert!(
		HostAt < InterfaceAt
			&& InterfaceAt
				< Flat
					.find(&crate::Support::Text::Squash::Fn(&format!(
						"Handler{{Surface:\"{Main}\""
					)))
					.expect("main row"),

		"RPC rows must be sorted by Surface: {Text}"
	);

	let _Digest = crate::Support::Text::Digest_Of::Fn(&Text);

	let Module =
		std::fs::read_to_string(Out.join("Module.rs")).expect("module");

	let ModuleFlat = crate::Support::Text::Squash::Fn(&Module);

	assert!(
		ModuleFlat.contains(&crate::Support::Text::Squash::Fn(
			"#[path = \"RPC.rs\"]"
		)),

		"{Module}"
	);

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

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
