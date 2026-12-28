//! # Emit::Test::RPC::Fn_Emits_Mountain_RPC_Method_Dispatch_Lookups_Compile_And_Run: Checks generated method/dispatch lookup functions compile and resolve by exact surface and by MainThread shape/method pa
//!
//! ## Contract
//!
//! - Leaf `RPC::Fn_Emits_Mountain_RPC_Method_Dispatch_Lookups_Compile_And_Run`
//!   of `Emit::Test`; the parent router contract applies.

/// Checks generated method/dispatch lookup functions compile and resolve by
/// exact surface and by MainThread shape/method pair.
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

	crate::Support::Override::Write_Protocol::Fn(
		&WaterDir,

		r#"{"shapeMethods":{"ExtHostCommandsShape":["$executeCommand"],"MainThreadCommandsShape":["$registerCommand"]}}"#,
	);

	Emit::Emit::Fn(&Mountain, &WaterDir).expect("emit");

	let SourcePath = Root.path().join("Lookup.rs");

	std::fs::write(&SourcePath, r#"
#[path = "Element/Mountain/Configuration/Generated/Water/Module.rs"]
mod Generated;

fn main() {
    use Generated::RPC::{
        DISPATCH_COUNT, Dispatch_Method, Find_Dispatch, Find_Method, METHOD_COUNT,
        Method_Known,
    };

    assert_eq!(METHOD_COUNT, 2);
    assert_eq!(DISPATCH_COUNT, 1);
    assert!(Method_Known("ExtHostRPC/MainThreadCommandsShape/$registerCommand"));
    assert!(Method_Known("ExtHostRPC/ExtHostCommandsShape/$executeCommand"));
    assert!(!Method_Known("ExtHostRPC/MainThreadCommandsShape/$missing"));
    let Method = Find_Method("ExtHostRPC/MainThreadCommandsShape/$registerCommand")
        .expect("method row");
    assert_eq!(Method.Shape, "MainThreadCommandsShape");
    assert_eq!(Method.Method, "$registerCommand");
    assert_eq!(Method.Side, "MainThread");
    let Dispatch = Find_Dispatch("ExtHostRPC/MainThreadCommandsShape/$registerCommand")
        .expect("dispatch row");
    assert_eq!(Dispatch.Shape, "MainThreadCommandsShape");
    assert_eq!(Dispatch.Method, "$registerCommand");
    let Same = Dispatch_Method("MainThreadCommandsShape", "$registerCommand")
        .expect("dispatch by pair");
    assert_eq!(Same.Surface, "ExtHostRPC/MainThreadCommandsShape/$registerCommand");
    assert!(Dispatch_Method("ExtHostCommandsShape", "$executeCommand").is_none());
    assert!(Find_Dispatch("ExtHostRPC/ExtHostCommandsShape/$executeCommand").is_none());
}
"#).expect("write lookup source");

	let Binary = Root.path().join("Lookup");

	let Output = std::process::Command::new("rustc")
		.args(["--edition", "2024", "--crate-name", "Lookup"])
		.arg("-o")
		.arg(&Binary)
		.arg(&SourcePath)
		.output()
		.expect("run rustc");

	assert!(
		Output.status.success(),

		"lookup harness must compile:\n{}",

		String::from_utf8_lossy(&Output.stderr)
	);

	let Run = std::process::Command::new(&Binary).output().expect("run lookup");

	assert!(
		Run.status.success(),

		"lookup harness must pass:\n{}",

		String::from_utf8_lossy(&Run.stderr)
	);

	drop(Root);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use Emit::Write;
