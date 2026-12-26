//! # Emit::Test::RPC::Fn_Emits_Mountain_RPC_Method_And_Dispatch_Rows_From_Protocol: Checks Mountain's RPC method and MainThread dispatch rows derive from `Protocol.json` `shapeMethods` plus explicit metho
//!
//! ## Contract
//!
//! - Leaf `RPC::Fn_Emits_Mountain_RPC_Method_And_Dispatch_Rows_From_Protocol`
//!   of `Emit::Test`; the parent router contract applies.

/// Checks Mountain's RPC method and MainThread dispatch rows derive from
/// `Protocol.json` `shapeMethods` plus explicit method rows, keep the shape
/// digest unchanged, and emit sorted rows with independent digests.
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

	Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit without protocol");

	let Out = crate::Support::Override::Generated::Fn(&Mountain);

	let BaseRPC =
		std::fs::read_to_string(Out.join("RPC.rs")).expect("base rpc");

	let BaseDigest = crate::Support::Text::Digest_Of::Fn(&BaseRPC);

	let BaseFlat = crate::Support::Text::Squash::Fn(&BaseRPC);

	assert!(
		BaseFlat.contains("pubconstMETHOD_COUNT:usize=0usize;"),

		"{BaseRPC}"
	);

	assert!(
		BaseFlat.contains("pubconstDISPATCH_COUNT:usize=0usize;"),

		"{BaseRPC}"
	);

	crate::Support::Override::Write_Protocol::Fn(
		&WaterDir,

		r#"{
  "shapeMethods": {
    "ExtHostCommandsShape": ["$registerCommand", "$executeCommand"],
    "MainThreadCommandsShape": ["$registerCommand"],
    "MainThreadThemingShape": [],
    "UnrelatedShape": ["$ignored"]
  }
}"#,
	);

	assert_eq!(
		Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit with protocol"),

		9,

		"4 surfaces + contract + module + matrix + rpc"
	);

	let Text = std::fs::read_to_string(Out.join("RPC.rs")).expect("read rpc");

	crate::Support::Text::Parse::Fn("RPC.rs", &Text);

	assert_eq!(
		BaseDigest,

		crate::Support::Text::Digest_Of::Fn(&Text),

		"shape Handler DIGEST must not change when methods arrive"
	);

	let Flat = crate::Support::Text::Squash::Fn(&Text);

	for Field in [
		"pubstructMethod",

		"pubconstMETHOD_DIGEST:&str",

		"pubconstMETHOD_COUNT:usize",

		"pubconstMETHODS:&[Method]=&[",

		"pubfnFind_Method(Surface:&str)->Option<&'staticMethod>",

		"pubfnMethod_Known(Surface:&str)->bool",

		"pubstructDispatch",

		"pubconstDISPATCH_DIGEST:&str",

		"pubconstDISPATCH_COUNT:usize",

		"pubconstDISPATCH:&[Dispatch]=&[",

		"pubfnFind_Dispatch(Surface:&str)->Option<&'staticDispatch>",

		"pubfnDispatch_Method(Shape:&str,Method:&str)->Option<&'staticDispatch>",

		"pubstructGap",

		"pubconstGAP_DIGEST:&str",

		"pubconstGAP_COUNT:usize",

		"pubconstGAPS:&[Gap]=&[",

		"pubfnFind_Gap(Surface:&str)->Option<&'staticGap>",

		"pubfnGap_Shape(Shape:&str)->Option<&'staticGap>",

		"pubfnGap_Known(Surface:&str)->bool",
	] {
		assert!(Flat.contains(Field), "missing {Field}: {Text}");
	}

	assert!(
		Flat.contains(&crate::Support::Text::Squash::Fn(
			"Method{Surface:\"ExtHostRPC/ExtHostCommandsShape/$executeCommand\",Shape:\"ExtHostCommandsShape\",Method:\"$executeCommand\",Side:\"ExtHost\",}"
		)),

		"{Text}"
	);

	assert!(
		Flat.contains(&crate::Support::Text::Squash::Fn(
			"Method{Surface:\"ExtHostRPC/MainThreadCommandsShape/$registerCommand\",Shape:\"MainThreadCommandsShape\",Method:\"$registerCommand\",Side:\"MainThread\",}"
		)),

		"{Text}"
	);

	assert!(
		!Flat.contains(&crate::Support::Text::Squash::Fn(
			"Method{Surface:\"ExtHostRPC/MainThreadThemingShape/$apply\""
		)),

		"zero-method shape must not get rows: {Text}"
	);

	assert!(
		!Flat.contains(&crate::Support::Text::Squash::Fn(
			"Shape:\"UnrelatedShape\""
		)),

		"unresolved shape methods must be ignored: {Text}"
	);

	assert!(
		Flat.contains(&crate::Support::Text::Squash::Fn(
			"Dispatch{Surface:\"ExtHostRPC/MainThreadCommandsShape/$registerCommand\",Shape:\"MainThreadCommandsShape\",Method:\"$registerCommand\",}"
		)),

		"{Text}"
	);

	assert!(
		!Flat.contains(&crate::Support::Text::Squash::Fn(
			"Dispatch{Surface:\"ExtHostRPC/ExtHostCommandsShape/$executeCommand\""
		)),

		"ExtHost methods must not enter the MainThread dispatch table: {Text}"
	);

	let ExecuteAt = Flat
		.find(&crate::Support::Text::Squash::Fn(
			"Method{Surface:\"ExtHostRPC/ExtHostCommandsShape/$executeCommand\"",
		))
		.expect("execute row");

	let RegisterAt = Flat
		.find(&crate::Support::Text::Squash::Fn(
			"Method{Surface:\"ExtHostRPC/ExtHostCommandsShape/$registerCommand\"",
		))
		.expect("register row");

	assert!(
		ExecuteAt < RegisterAt
			&& RegisterAt
				< Flat
					.find(&crate::Support::Text::Squash::Fn(
						"Method{Surface:\"ExtHostRPC/MainThreadCommandsShape/$registerCommand\"",
					))
					.expect("main row"),

		"method rows must be sorted by Surface: {Text}"
	);

	assert_eq!(
		crate::Support::Text::Named_Digest::Fn(&Text, "METHOD_DIGEST"),

		Hosted::Digest::Bytes::Fn([
		"ExtHostRPC/ExtHostCommandsShape/$executeCommand|ExtHostCommandsShape|$executeCommand|ExtHost",

		"ExtHostRPC/ExtHostCommandsShape/$registerCommand|ExtHostCommandsShape|$registerCommand|ExtHost",

		"ExtHostRPC/MainThreadCommandsShape/$registerCommand|MainThreadCommandsShape|$registerCommand|MainThread",
	]
	.join("\n").as_bytes()),

		"METHOD_DIGEST must cover every method row"
	);

	assert_eq!(
		crate::Support::Text::Named_Digest::Fn(&Text, "DISPATCH_DIGEST"),

		Hosted::Digest::Bytes::Fn("ExtHostRPC/MainThreadCommandsShape/$registerCommand|MainThreadCommandsShape|$registerCommand".as_bytes()),

		"DISPATCH_DIGEST must cover every MainThread method row"
	);

	assert!(
		Flat.contains(&crate::Support::Text::Squash::Fn(
			"Gap{Surface:\"ExtHostRPC/MainThreadThemingShape\",Shape:\"MainThreadThemingShape\",Reason:\"EmptyShapeMethods\",}"
		)),

		"zero-method MainThread shape must get an explicit gap row: {Text}"
	);

	assert!(
		!Flat.contains(&crate::Support::Text::Squash::Fn(
			"Dispatch{Surface:\"ExtHostRPC/MainThreadThemingShape"
		)),

		"zero-method MainThread shape must not get dispatch rows: {Text}"
	);

	assert_eq!(
		crate::Support::Text::Named_Digest::Fn(&Text, "GAP_DIGEST"),

		Hosted::Digest::Bytes::Fn("ExtHostRPC/MainThreadThemingShape|MainThreadThemingShape|EmptyShapeMethods".as_bytes()),

		"GAP_DIGEST must cover every explicit gap row"
	);

	let Rlib = Root.path().join("libGeneratedMethods.rlib");

	let Output = std::process::Command::new("rustc")
		.args([
			"--edition",

			"2024",

			"--crate-type",

			"lib",

			"--crate-name",

			"GeneratedMethods",
		])
		.arg("-o")
		.arg(&Rlib)
		.arg(Out.join("Module.rs"))
		.output()
		.expect("run rustc");

	assert!(
		Output.status.success(),

		"generated tree with RPC method/dispatch rows must compile:\n{}",

		String::from_utf8_lossy(&Output.stderr)
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
