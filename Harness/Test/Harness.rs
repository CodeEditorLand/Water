//! # Harness::Test::Harness: offline harness tests
//!
//! ## Contract
//!
//! - `Port_*`, `Missing_Editor_*`, `Editor_Without_*`, `WaterDir_*`: prove
//!   input validation and refusal codes.
//! - `Launch_*`, `Server_*`, `Home_*`, `Probe_*`, `Synthetic_*`,
//!   `Environment_*`: prove path derivation, entry selection, probe resolution
//!   and synthetic gating.
//! - `Events_*`, `ExtHost_*`, `Ready_*`, `Activate_*`, `Child_*`, `Logs_*`:
//!   prove event assembly, store merging and export, per-target switch-row
//!   presence, ext-host framing and vsda stubbing, target filtering, activation
//!   payloads, child cleanup and log capture.
//! - `MUST` fail the test when any asserted rule does not hold.
//!
//! ## Limits
//!
//! - No running VS Code server or live extension host is exercised.
//! - `Server_Reusable_Resolves_Rest_Target_Tree` skips when `WATER_REBUILD=1`.
//! - Unix-only tests are skipped on non-Unix targets.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{
	path::{Path, PathBuf},
	process::{Command, Stdio},
};

use ::Harness::Harness::{
	self,
	Activate,
	CDP,
	Child,
	Environment,
	Events,
	ExtHost,
	Home,
	Launch,
	Live,
	Logs,
	Probe,
	Ready,
	Server,
	Supervisor,
	Synthetic,
	Validate,
};

/// Creates a temp Editor tree with `src/` and an empty `package.json`.
fn EditorTree() -> tempfile::TempDir {
	let Root = tempfile::tempdir().unwrap();

	std::fs::create_dir_all(Root.path().join("src")).unwrap();

	std::fs::write(Root.path().join("package.json"), "{}").unwrap();

	Root
}

/// Proves port `0` is refused as `Port_Invalid` before the Editor is checked.
#[tokio::test]
async fn Port_Zero_Is_Refused_Before_Editor() {
	let Water = tempfile::tempdir().unwrap();

	assert_eq!(
		Harness::Fn(&Water.path().join("no-editor-here"), Water.path(), 0)
			.await
			.unwrap_err(),
		"Port_Invalid"
	);
}

/// Proves a missing Editor directory is refused as `Editor_Missing`.
#[tokio::test]
async fn Missing_Editor_Is_Refused() {
	let Water = tempfile::tempdir().unwrap();

	assert_eq!(
		Harness::Fn(&Water.path().join("no-editor-here"), Water.path(), 9333)
			.await
			.unwrap_err(),
		"Editor_Missing"
	);
}

/// Proves an Editor without `package.json` is refused as
/// `Editor_Package_Missing`.
#[tokio::test]
async fn Editor_Without_Package_JSON_Is_Refused() {
	let Editor = tempfile::tempdir().unwrap();

	std::fs::create_dir_all(Editor.path().join("src")).unwrap();

	assert_eq!(
		Harness::Fn(Editor.path(), tempfile::tempdir().unwrap().path(), 9333)
			.await
			.unwrap_err(),
		"Editor_Package_Missing"
	);
}

/// Proves an Editor without `src/` is refused as `Editor_Source_Missing`.
#[tokio::test]
async fn Editor_Without_Source_Is_Refused() {
	let Editor = tempfile::tempdir().unwrap();

	std::fs::write(Editor.path().join("package.json"), "{}").unwrap();

	assert_eq!(
		Harness::Fn(Editor.path(), tempfile::tempdir().unwrap().path(), 9333)
			.await
			.unwrap_err(),
		"Editor_Source_Missing"
	);
}

/// Proves a file at the Water directory path is refused as `WaterDir_Invalid`.
#[tokio::test]
async fn WaterDir_That_Is_A_File_Is_Refused() {
	let Editor = EditorTree();

	let Parent = tempfile::tempdir().unwrap();

	let Water = Parent.path().join("not-a-directory");

	std::fs::write(&Water, "file").unwrap();

	assert_eq!(
		Harness::Fn(Editor.path(), &Water, 9333).await.unwrap_err(),
		"WaterDir_Invalid"
	);
}

/// Proves `Validate::Port` refuses `0` and accepts `1..=65535`.
#[test]
fn Port_Validation_Accepts_Non_Zero() {
	assert_eq!(Validate::Port(0), Err("Port_Invalid".into()));

	assert!(Validate::Port(1).is_ok());

	assert!(Validate::Port(65535).is_ok());
}

/// Proves `Validate::Editor` accepts a tree with `src/` and refuses a missing
/// path.
#[test]
fn Editor_Validation_Accepts_A_Tree() {
	let Editor = EditorTree();

	assert!(Validate::Editor(Editor.path()).is_ok());

	assert_eq!(
		Validate::Editor(Path::new("/nonexistent-editor-xyz")),
		Err("Editor_Missing".into())
	);
}

/// Proves `Validate::WaterDir` refuses an empty path.
#[test]
fn WaterDir_Validation_Refuses_Empty_Path() {
	assert_eq!(
		Validate::WaterDir(Path::new("")),
		Err("WaterDir_Invalid".into())
	);
}

/// Proves launch arguments carry the inspector, host, extensions, port, token
/// and data flags but not extension-development flags.
#[test]
fn Launch_Arguments_Carry_Inspector_Extensions_And_Server_Flags() {
	let Settings = Launch::Settings {
		Entry:"serve.js".to_string(),

		ExtensionsDir:PathBuf::from("/server/extensions"),

		Environment:Vec::new(),

		LogDir:PathBuf::from("/water/Harness"),

		Port:9333,

		Remove:Vec::new(),

		ServerDataDir:PathBuf::from("/water/Harness/Server/Data"),

		ServerPort:8001,

		UserDataDir:PathBuf::from("/water/Harness/Server/User"),
	};

	let Args = Settings.Arguments();

	assert_eq!(
		Args,
		vec![
			"--inspect=127.0.0.1:9333".to_string(),
			"serve.js".to_string(),
			"--host".to_string(),
			"127.0.0.1".to_string(),
			"--extensions-dir".to_string(),
			"/server/extensions".to_string(),
			"--port".to_string(),
			"8001".to_string(),
			"--without-connection-token".to_string(),
			"--user-data-dir".to_string(),
			"/water/Harness/Server/User".to_string(),
			"--server-data-dir".to_string(),
			"/water/Harness/Server/Data".to_string()
		]
	);

	assert!(!Args.iter().any(|Arg| Arg == "--inspect-extensions"));

	assert!(!Args.iter().any(|Arg| Arg == "--extensionDevelopmentPath"));
}

/// Proves `Launch::Settings::New` derives extension and user/server data
/// directories under the server and Water roots.
#[test]
fn Launch_Settings_Derive_Extensions_And_Data_Under_Server_And_Water_Dir() {
	let Settings = Launch::Settings::New(
		Path::new("/server"),
		Path::new("/water"),
		"serve.js",
		9333,
		8001,
	);

	assert_eq!(Settings.ExtensionsDir, PathBuf::from("/server/extensions"));

	assert_eq!(
		Settings.UserDataDir,
		PathBuf::from("/water/Harness/Server/User")
	);

	assert_eq!(
		Settings.ServerDataDir,
		PathBuf::from("/water/Harness/Server/Data")
	);
}

/// Proves `Server::Entry` refuses a missing entry and prefers `serve.js` over
/// `out/server-main.js`.
#[test]
fn Server_Entry_Prefers_Serve_Then_Server_Main() {
	let Root = tempfile::tempdir().unwrap();

	assert_eq!(Server::Entry(Root.path()).unwrap_err(), "Server_Entry_Missing");

	std::fs::create_dir_all(Root.path().join("out")).unwrap();

	std::fs::write(Root.path().join("out/server-main.js"), "//").unwrap();

	assert_eq!(Server::Entry(Root.path()).unwrap(), "out/server-main.js");

	std::fs::write(Root.path().join("serve.js"), "//").unwrap();

	assert_eq!(Server::Entry(Root.path()).unwrap(), "serve.js");
}

/// Proves `Server::Root` refuses a tree without a server root as
/// `Server_Tree_Missing`.
#[test]
fn Server_Root_Refuses_Missing_Tree() {
	assert_eq!(
		Server::Root(tempfile::tempdir().unwrap().path()).unwrap_err(),
		"Server_Tree_Missing"
	);
}

/// Proves `Server::Target` ends in `Target/Microsoft/VSCode`.
#[test]
fn Server_Target_Uses_Rest_Default_Layout() {
	assert!(
		Server::Target(Path::new("/rest")).ends_with("Target/Microsoft/VSCode")
	);
}

/// Proves `Server::Reusable_Tree` requires both an entry and
/// `extensions.manifest.json`.
#[test]
fn Server_Reusable_Tree_Requires_Entry_And_Manifest() {
	let Root = tempfile::tempdir().unwrap();

	assert!(!Server::Reusable_Tree(Root.path()));

	std::fs::write(Root.path().join("serve.js"), "//").unwrap();

	assert!(!Server::Reusable_Tree(Root.path()));

	std::fs::write(Root.path().join("extensions.manifest.json"), "{}").unwrap();

	assert!(Server::Reusable_Tree(Root.path()));

	let OutOnly = tempfile::tempdir().unwrap();

	std::fs::create_dir_all(OutOnly.path().join("out")).unwrap();

	std::fs::write(OutOnly.path().join("out/server-main.js"), "//").unwrap();

	std::fs::write(OutOnly.path().join("extensions.manifest.json"), "{}")
		.unwrap();

	assert!(Server::Reusable_Tree(OutOnly.path()));
}

/// Proves `Server::Reusable` finds a tree under
/// `<Rest>/Target/Microsoft/VSCode` unless `WATER_REBUILD=1`.
#[test]
fn Server_Reusable_Resolves_Rest_Target_Tree() {
	if std::env::var("WATER_REBUILD").ok().as_deref() == Some("1") {
		return;
	}

	let Base = tempfile::tempdir().unwrap();

	let RestRoot = Base.path().join("Rest");

	let Tree = RestRoot.join("Target/Microsoft/VSCode");

	std::fs::create_dir_all(&Tree).unwrap();

	std::fs::write(Tree.join("serve.js"), "//").unwrap();

	std::fs::write(Tree.join("extensions.manifest.json"), "{}").unwrap();

	assert!(Server::Reusable(&RestRoot));
}

/// Proves `Home` paths end at the Water harness, Rest, Land and debug probe
/// locations.
#[test]
fn Home_Points_At_The_Water_Harness_Rest_And_Land_Probe() {
	assert!(Home::Root().ends_with("Element/Water/Harness"));

	assert!(Home::Rest().ends_with("Element/Rest"));

	assert!(Home::Land().ends_with("Land"));

	assert!(Home::Probe().ends_with("Target/debug/probe.node"));
}

/// Proves probe resolution prefers a given path, then Water-dir candidates,
/// then the Land fallback.
#[test]
fn Probe_Resolve_Prefers_Given_Then_Water_Dir_Then_Land_Fallback() {
	let Root = tempfile::tempdir().unwrap();

	let Missing = Root.path().join("missing-probe.node");

	assert_eq!(
		Probe::Resolve_With(Root.path(), "  ", &Missing),
		Err("Probe_Missing".into())
	);

	assert_eq!(
		Probe::Resolve_With(Root.path(), " /abs/probe.node ", &Missing)
			.unwrap(),
		"/abs/probe.node"
	);

	let Fallback = tempfile::tempdir().unwrap();

	let LandProbe = Fallback.path().join("Target/debug/probe.node");

	std::fs::create_dir_all(LandProbe.parent().unwrap()).unwrap();

	std::fs::write(&LandProbe, "x").unwrap();

	assert_eq!(
		Probe::Resolve_With(Root.path(), "", &LandProbe).unwrap(),
		std::fs::canonicalize(&LandProbe).unwrap().to_string_lossy()
	);

	std::fs::write(Root.path().join("probe.node"), "x").unwrap();

	assert_eq!(
		Probe::Resolve_With(Root.path(), "", &LandProbe).unwrap(),
		std::fs::canonicalize(Root.path().join("probe.node"))
			.unwrap()
			.to_string_lossy()
	);

	let Debug = tempfile::tempdir().unwrap();

	std::fs::create_dir_all(Debug.path().join("debug")).unwrap();

	std::fs::write(Debug.path().join("debug/probe.node"), "x").unwrap();

	assert_eq!(
		Probe::Resolve_With(Debug.path(), "", &LandProbe).unwrap(),
		std::fs::canonicalize(Debug.path().join("debug/probe.node"))
			.unwrap()
			.to_string_lossy()
	);
}

/// Proves a relative `WaterDir` resolves to an absolute canonical probe path.
#[test]
fn Probe_Resolve_Returns_Absolute_Path_For_Relative_Water_Dir() {
	let Cwd = std::env::current_dir().unwrap();

	let Root = tempfile::Builder::new()
		.prefix(".probe-relative-")
		.tempdir_in(&Cwd)
		.unwrap();

	std::fs::create_dir_all(Root.path().join("debug")).unwrap();

	let ProbeFile = Root.path().join("debug/probe.node");

	std::fs::write(&ProbeFile, "x").unwrap();

	let Resolved = Probe::Resolve_With(
		Root.path().strip_prefix(&Cwd).unwrap(),
		"",
		&Cwd.join("missing-probe.node"),
	)
	.unwrap();

	assert!(Path::new(&Resolved).is_absolute());

	assert_eq!(
		Resolved,
		std::fs::canonicalize(&ProbeFile).unwrap().to_string_lossy()
	);
}

/// Proves probe candidates start with Water `probe.node` and
/// `debug/probe.node` and include the Land debug probe.
#[test]
fn Probe_Candidates_Include_Land_Target_Debug_Probe() {
	let Root = tempfile::tempdir().unwrap();

	let Candidates = Probe::Candidates(Root.path());

	assert_eq!(Candidates[0], Root.path().join("probe.node"));

	assert_eq!(Candidates[1], Root.path().join("debug/probe.node"));

	assert!(Candidates[2].ends_with("Target/debug/probe.node"));
}

/// Proves `Synthetic::Prepare` is a no-op without `Schema.json` and refuses a
/// missing dictionary as `Dictionary_Missing`.
#[test]
fn Synthetic_Is_Noop_Without_Schema_And_Refuses_Missing_Dictionary() {
	let Water = tempfile::tempdir().unwrap();

	let ServerRoot = tempfile::tempdir().unwrap();

	assert!(
		Synthetic::Prepare(Water.path(), ServerRoot.path()).unwrap().is_none()
	);

	std::fs::write(Water.path().join("Schema.json"), "{}").unwrap();

	assert_eq!(
		Synthetic::Prepare(Water.path(), ServerRoot.path()).unwrap_err(),
		"Dictionary_Missing"
	);
}

/// Proves `Environment::Directory` resolves to
/// `<Water>/Harness/Environment/production`.
#[test]
fn Environment_Directory_Is_Under_Water_Dir() {
	assert_eq!(
		Environment::Directory(Path::new("/water")),
		PathBuf::from("/water/Harness/Environment/production")
	);
}

/// Proves `Events::Fn` records context, targets, per-target counts, drain pairs
/// and flattened events including non-JSON text.
#[test]
fn Events_Assemble_And_Flatten_Drain_Pairs() {
	let Context = Events::Context {
		Editor:Path::new("/editor"),

		Installed:7,

		Port:9333,

		ServerRoot:Path::new("/server"),

		Synthetic:None,

		WaterDir:Path::new("/water"),
	};

	let Target = vec!["ws://127.0.0.1:9333/devtools/page/1".to_string()];

	let Drained = vec![
		(
			"ws://127.0.0.1:9333/devtools/page/1".to_string(),
			r#"[{"Port":"A"},{"Port":"B"}]"#.to_string(),
		),
		(
			"ws://127.0.0.1:9333/devtools/page/1".to_string(),
			r#"{"error":"boom"}"#.to_string(),
		),
		(
			"ws://127.0.0.1:9333/devtools/page/1".to_string(),
			"not-json".to_string(),
		),
	];

	let Value = Events::Fn(&Context, &Target, &Drained);

	assert_eq!(Value["port"], 9333);

	assert_eq!(Value["environment"]["installed"], 7);

	assert_eq!(Value["environment"]["role"], "production");

	assert_eq!(Value["synthetic"]["prepared"], false);

	assert_eq!(Value["targets"].as_array().unwrap().len(), 1);

	assert_eq!(Value["drained"].as_array().unwrap().len(), 3);

	assert_eq!(Value["counts"]["ws://127.0.0.1:9333/devtools/page/1"], 4);

	assert_eq!(Value["drained"][0]["count"], 2);

	assert_eq!(Value["events"].as_array().unwrap().len(), 4);

	assert_eq!(Value["events"][0]["Port"], "A");

	assert_eq!(Value["events"][2]["error"], "boom");

	assert_eq!(Value["events"][3], "not-json");
}

/// Proves the main target has a non-zero count and every target carries the
/// `CDP/switch` row recorded when the probe is switched on.
#[test]
fn Events_Main_Target_Records_Switch_Row_Per_Target() {
	let Main = "ws://127.0.0.1:9229/devtools/page/1";

	let ExtHost = "ws://127.0.0.1:9230/devtools/page/2";

	let Context = Events::Context {
		Editor:Path::new("/editor"),

		Installed:0,

		Port:9229,

		ServerRoot:Path::new("/server"),

		Synthetic:None,

		WaterDir:Path::new("/water"),
	};

	let Target = vec![Main.to_string(), ExtHost.to_string()];

	let Drained = vec![
		(
			Main.to_string(),
			serde_json::to_string(&vec![EventRow("CDP/switch", 1)]).unwrap(),
		),
		(
			ExtHost.to_string(),
			serde_json::to_string(&vec![
				EventRow("CDP/switch", 2),
				EventRow("VSCodeAPI/commands/executeCommand", 2),
			])
			.unwrap(),
		),
	];

	let Value = Events::Fn(&Context, &Target, &Drained);

	assert!(
		Value["counts"][Main].as_u64().unwrap_or(0) > 0,
		"main target count was zero"
	);

	let DrainedRows = Value["drained"].as_array().unwrap();

	assert_eq!(DrainedRows.len(), 2);

	for Row in DrainedRows {
		let Target = Row["target"].as_str().unwrap();

		assert!(
			Row["events"]
				.as_array()
				.unwrap()
				.iter()
				.any(|Event| Event["Port"].as_str() == Some("CDP/switch")),
			"target {} did not record CDP/switch",
			Target
		);
	}
}

/// Proves `Events::Fn` records prepared synthetic extension methods and path.
#[test]
fn Events_Record_Prepared_Synthetic() {
	let Prepared = Synthetic::Prepared {
		Methods:5,

		Path:PathBuf::from("/server/extensions/water-probe"),
	};

	let Context = Events::Context {
		Editor:Path::new("/editor"),

		Installed:0,

		Port:9229,

		ServerRoot:Path::new("/server"),

		Synthetic:Some(&Prepared),

		WaterDir:Path::new("/water"),
	};

	let Value = Events::Fn(&Context, &[], &[]);

	assert_eq!(Value["synthetic"]["prepared"], true);

	assert_eq!(Value["synthetic"]["methods"], 5);

	assert_eq!(Value["synthetic"]["path"], "/server/extensions/water-probe");
}

/// Proves `CDP::Fn` keeps only `CDP` and `Renderer` rows, sorts and dedupes
/// targets, and digests the compact events array.
#[test]
fn CDP_Splits_CDP_And_Renderer_Rows_With_Sorted_Targets_And_Digest() {
	let Root = tempfile::tempdir().unwrap();

	let Context = Events::Context {
		Editor:Path::new("/editor"),

		Installed:0,

		Port:9231,

		ServerRoot:Path::new("/server"),

		Synthetic:None,

		WaterDir:Root.path(),
	};

	let Row = |Port:&str, Flow:&str, PID:u32| {
		serde_json::json!({
			"ArgsBytes": 0,
			"DurationMS": 0,
			"Error": false,
			"Flow": Flow,
			"PID": PID,
			"Port": Port,
			"ResultBytes": 0,
			"Stack": []
		})
	};

	let Events = serde_json::json!({
		"drained": [
			{
				"events": [
					Row("CDP/switch", "flow", 10),
					Row("ExtHostRPC/ExtHostCommands", "rpc/1", 10),
					Row("VSCodeAPI/window/showInformationMessage", "ui/ok", 12),
					Row("Node/fs/readFileSync", "flow", 10)
				],
				"target": "ws://127.0.0.1:9231/a"
			},
			{
				"events": [Row("Shock/Drain", "cdp/2", 20)],
				"target": "ws://127.0.0.1:63123/b"
			}
		],
		"port": 9231,
		"targets": [
			"ws://127.0.0.1:9231/a",
			"ws://127.0.0.1:63123/b",
			"ws://127.0.0.1:9231/a"
		]
	});

	let Value = CDP::Fn(&Context, &Events).expect("CDP split");

	assert_eq!(Value["counts"]["cdp"], 2);

	assert_eq!(Value["counts"]["renderer"], 1);

	assert_eq!(Value["counts"]["events"], 3);

	assert_eq!(Value["port"], 9231);

	assert_eq!(
		Value["waterDir"].as_str(),
		Some(Root.path().to_string_lossy().to_string().as_str())
	);

	assert_eq!(
		Value["targets"],
		serde_json::json!(["ws://127.0.0.1:63123/b", "ws://127.0.0.1:9231/a"])
	);

	let Items = Value["events"].as_array().expect("events array");

	assert_eq!(Items.len(), 3);

	assert_eq!(Items[0]["Port"], "CDP/switch");

	assert_eq!(Items[1]["Port"], "VSCodeAPI/window/showInformationMessage");

	assert_eq!(Items[2]["Port"], "Shock/Drain");

	assert_eq!(
		Value["digest"].as_str(),
		Some(
			Hosted::Digest::Bytes_Fn(
				serde_json::to_string(Items)
					.expect("compact events")
					.as_bytes()
			)
			.as_str()
		)
	);

	assert_eq!(CDP::Fn(&Context, &Events).expect("repeat CDP split"), Value);
}

/// Proves `CDP::Write` writes the deterministic sidecar file at
/// `<WaterDir>/Harness/CDP.json`.
#[test]
fn CDP_Write_Writes_Deterministic_Sidecar_File() {
	let Root = tempfile::tempdir().unwrap();

	let Context = Events::Context {
		Editor:Path::new("/editor"),

		Installed:0,

		Port:9231,

		ServerRoot:Path::new("/server"),

		Synthetic:None,

		WaterDir:Root.path(),
	};

	let Events = serde_json::json!({
		"drained": [{
			"events": [
				{
					"ArgsBytes": 0,
					"DurationMS": 0,
					"Error": false,
					"Flow": "flow",
					"PID": 10,
					"Port": "CDP/switch",
					"ResultBytes": 0,
					"Stack": []
				},
				{
					"ArgsBytes": 0,
					"DurationMS": 0,
					"Error": false,
					"Flow": "ui/ok",
					"PID": 12,
					"Port": "VSCodeAPI/window/showInformationMessage",
					"ResultBytes": 0,
					"Stack": []
				}
			],
			"target": "ws://127.0.0.1:9231/a"
		}],
		"port": 9231,
		"targets": ["ws://127.0.0.1:9231/a"]
	});

	let First = CDP::Write(&Context, &Events).expect("first CDP write");

	let Path = CDP::Path(Root.path());

	assert_eq!(First, CDP::Write(&Context, &Events).expect("second CDP write"));

	assert_eq!(
		std::fs::read(&Path).expect("sidecar bytes"),
		std::fs::read(&Path).expect("sidecar bytes")
	);

	assert_eq!(Hosted::JSON::Read::Fn(&Path).expect("sidecar parses"), First);

	assert_eq!(First["counts"]["cdp"], 1);

	assert_eq!(First["counts"]["renderer"], 1);
}

/// Proves `CDP::Fn` refuses an events document without `drained`.
#[test]
fn CDP_Refuses_Malformed_Events() {
	let Root = tempfile::tempdir().unwrap();

	let Context = Events::Context {
		Editor:Path::new("/editor"),

		Installed:0,

		Port:9231,

		ServerRoot:Path::new("/server"),

		Synthetic:None,

		WaterDir:Root.path(),
	};

	let Error = CDP::Fn(&Context, &serde_json::json!({ "events": [] }))
		.expect_err("malformed events");

	assert!(Error.contains("expected drained events"), "unexpected: {Error}");
}

/// Proves `ExtHost::Disable_Stub_Vsda` moves a stub `vsda` to `vsda.disabled`
/// and keeps a real module.
#[test]
fn ExtHost_Disables_Stub_Vsda_But_Keeps_Real_Module() {
	let Root = tempfile::tempdir().unwrap();

	let Vsda = Root.path().join("node_modules/vsda");

	std::fs::create_dir_all(&Vsda).unwrap();

	std::fs::write(Vsda.join("index.js"), "console.log('hello')\n").unwrap();

	ExtHost::Vsda::Disable_Stub_Vsda(Root.path()).unwrap();

	assert!(!Vsda.exists());

	assert!(Root.path().join("node_modules/vsda.disabled").is_dir());

	let Real = tempfile::tempdir().unwrap();

	let RealVsda = Real.path().join("node_modules/vsda");

	std::fs::create_dir_all(&RealVsda).unwrap();

	std::fs::write(
		RealVsda.join("index.js"),
		"exports.validator = class {}; exports.signer = class {};",
	)
	.unwrap();

	ExtHost::Vsda::Disable_Stub_Vsda(Real.path()).unwrap();

	assert!(RealVsda.is_dir());
}

/// Proves `ExtHost::Frame` and `Control_Frame` encode a 13-byte control header
/// and body.
#[test]
fn ExtHost_Frame_Encodes_Control_Header_And_Body() {
	let Frame = ExtHost::Frame::Frame(2, b"hi");

	assert_eq!(Frame.len(), 13 + 2);

	assert_eq!(Frame[0], 2);

	assert_eq!(&Frame[1..9], &[0u8; 8]);

	assert_eq!(
		u32::from_be_bytes([Frame[9], Frame[10], Frame[11], Frame[12]]),
		2
	);

	assert_eq!(&Frame[13..], b"hi");

	let Control = ExtHost::Frame::Control_Frame(r#"{"type":"auth"}"#);

	assert_eq!(Control[0], 2);

	assert_eq!(&Control[13..], br#"{"type":"auth"}"#);
}

/// Proves `Ready::Filter` keeps distinct node/untyped targets with debugger
/// URLs, drops page and URL-less entries, and deduplicates URLs.
#[test]
fn Ready_Filter_Keeps_Node_Target_With_Debugger_Urls() {
	assert_eq!(
		Ready::Filter(&serde_json::json!([
			{
				"id":"1",
				"title":"node /server/serve.js",
				"type":"node",
				"webSocketDebuggerUrl":"ws://127.0.0.1:9229/devtools/page/1"
			},

			{
				"id":"2",
				"title":"page",
				"type":"page",
				"webSocketDebuggerUrl":"ws://127.0.0.1:9229/devtools/page/2"
			},

			{
				"id":"3",
				"title":"node no url",
				"type":"node"
			},

			{
				"id":"4",
				"title":"duplicate",
				"type":"node",
				"webSocketDebuggerUrl":"ws://127.0.0.1:9229/devtools/page/1"
			},

			{
				"id":"5",
				"title":"ext host",
				"webSocketDebuggerUrl":"ws://127.0.0.1:9230/devtools/page/5"
			}
		])),
		vec![
			"ws://127.0.0.1:9229/devtools/page/1".to_string(),
			"ws://127.0.0.1:9230/devtools/page/5".to_string()
		]
	);
}

/// Proves `Ready::Target` fetches a JSON target list and filters it to node
/// targets with URLs.
#[tokio::test]
async fn Ready_Target_Fetches_And_Filters_JSON_List() {
	use tokio::io::{AsyncReadExt, AsyncWriteExt};

	let Listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();

	assert_eq!(
		(loop {
			match Ready::Target(&Listener.local_addr().unwrap().to_string())
				.await
			{
				Ok(URLs) => break URLs,

				Err(Error)
					if tokio::time::Instant::now()
						< (tokio::time::Instant::now()
							+ std::time::Duration::from_secs(15)) =>
				{
					let _ = Error;

					tokio::time::sleep(std::time::Duration::from_millis(25))
						.await;
				},

				Err(Error) => panic!("Ready_Target failed: {Error}"),
			}
		}),
		vec!["ws://127.0.0.1:9999/devtools/page/1".to_string()]
	);

	tokio::spawn(async move {
		loop {
			let Ok((mut Socket, _)) = Listener.accept().await else {
				break;
			};

			let Body = r#"[{"id":"1","type":"node","webSocketDebuggerUrl":"ws://127.0.0.1:9999/devtools/page/1"},{"id":"2","type":"page","webSocketDebuggerUrl":"ws://127.0.0.1:9999/devtools/page/2"}]"#;

			let Response = format!(
				"HTTP/1.1 200 OK\r\nContent-Type: \
				 application/json\r\nContent-Length: {}\r\nConnection: \
				 close\r\n\r\n{}",
				Body.len(),

				Body
			);

			let _ = async {
				let mut Buffer = [0u8; 2048];

				let _ = Socket.read(&mut Buffer).await;

				Socket.write_all(Response.as_bytes()).await?;

				Socket.shutdown().await
			}
			.await;
		}
	}).abort();
}

/// Proves `Activate` frame, RPC request/reply encoding and parsing, and default
/// reply values round-trip.
#[test]
fn Activate_Frame_Rpc_And_Parse_Round_Trip() {
	let Frame = Activate::Frame(Activate::Regular, 7, 3, b"hi");

	assert_eq!(Frame.len(), 13 + 2);

	assert_eq!(Frame[0], Activate::Regular);

	assert_eq!(u32::from_be_bytes([Frame[1], Frame[2], Frame[3], Frame[4]]), 7);

	assert_eq!(u32::from_be_bytes([Frame[5], Frame[6], Frame[7], Frame[8]]), 3);

	assert_eq!(
		u32::from_be_bytes([Frame[9], Frame[10], Frame[11], Frame[12]]),
		2
	);

	assert_eq!(&Frame[13..], b"hi");

	let Body = Activate::Rpc_Request(
		4,
		Activate::ExtHostWorkspace,
		"$initializeWorkspace",
		&Activate::Workspace_Args(),
	);

	assert_eq!(Body[0], Activate::Request);

	assert_eq!(u32::from_be_bytes([Body[1], Body[2], Body[3], Body[4]]), 4);

	let (Req, Proxy, Method) = Activate::Parse_Request(&Body).unwrap();

	assert_eq!(Req, 4);

	assert_eq!(Proxy, Activate::ExtHostWorkspace);

	assert_eq!(Method, "$initializeWorkspace");

	let Reply = Activate::Rpc_Reply_JSON(4, &serde_json::json!(null));

	assert_eq!(Reply[0], Activate::Reply);

	assert_eq!(u32::from_be_bytes([Reply[1], Reply[2], Reply[3], Reply[4]]), 4);

	assert_eq!(&Reply[9..], b"null");

	assert_eq!(
		Activate::Reply_For("$initializeExtensionStorage"),
		serde_json::json!(null)
	);

	assert_eq!(Activate::Reply_For("$showOpenDialog"), serde_json::json!(null));

	assert_eq!(Activate::Reply_For("$showSaveDialog"), serde_json::json!(null));

	assert_eq!(Activate::Reply_For("$checkExists"), serde_json::json!(false));

	assert_eq!(Activate::Reply_For("$getKeys"), serde_json::json!([]));

	assert_eq!(Activate::Reply_For("$anythingElse"), serde_json::json!(null));
}

/// Proves `Activate::Config_Data` has empty contents, keys and overrides for
/// every scope and empty folders/scopes.
#[test]
fn Activate_Config_Data_Has_Empty_Models_And_Scopes() {
	let Config = Activate::Config_Data();

	for Key in [
		"defaults",
		"policy",
		"application",
		"userLocal",
		"userRemote",
		"workspace",
	] {
		assert_eq!(Config[Key]["contents"], serde_json::json!({}));

		assert_eq!(Config[Key]["keys"], serde_json::json!([]));

		assert_eq!(Config[Key]["overrides"], serde_json::json!([]));
	}

	assert_eq!(Config["folders"], serde_json::json!([]));

	assert_eq!(Config["configurationScopes"], serde_json::json!([]));
}

/// Proves `Activate::Init_Data` includes the synthetic extension description,
/// location, `myExtensions` and activation events.
#[test]
fn Activate_Init_Data_Carries_Synthetic_Extension_And_Activation() {
	let Root = tempfile::tempdir().unwrap();

	let Extension = Root.path().join("extensions/water-probe");

	std::fs::create_dir_all(&Extension).unwrap();

	std::fs::write(
		Extension.join("package.json"),

		r#"{"name":"water-probe","publisher":"water","main":"./extension.js","activationEvents":["*"],"version":"0.0.1"}"#,
	)
	.unwrap();

	let Water = Root.path().join("water");

	let Server = Root.path().join("server");

	let Prepared = Synthetic::Prepared { Methods:35, Path:Extension.clone() };

	let Data = Activate::Init_Data(&Server, &Water, Some(&Prepared)).unwrap();

	assert_eq!(Data["autoStart"], true);

	assert_eq!(Data["extensions"]["versionId"], 0);

	let All = Data["extensions"]["allExtensions"].as_array().unwrap();

	assert_eq!(All.len(), 1);

	assert_eq!(All[0]["id"], "water.water-probe");

	assert_eq!(All[0]["identifier"]["value"], "water.water-probe");

	assert_eq!(All[0]["identifier"]["_lower"], "water.water-probe");

	assert_eq!(All[0]["extensionLocation"]["scheme"], "file");

	assert_eq!(All[0]["extensionLocation"]["$mid"], 1);

	assert_eq!(All[0]["isBuiltin"], false);

	assert_eq!(
		Data["extensions"]["myExtensions"],
		serde_json::json!(["water.water-probe"])
	);

	assert_eq!(
		Data["extensions"]["activationEvents"]["water.water-probe"],
		serde_json::json!(["*"])
	);

	assert_eq!(Data["environment"]["appLanguage"], "en");

	assert_eq!(Data["remote"]["isRemote"], true);

	assert_eq!(Data["environment"]["appRoot"]["scheme"], "file");
}

/// Proves `Activate::Init_Data` returns empty extension lists and activation
/// events without a synthetic extension.
#[test]
fn Activate_Init_Data_Is_Empty_Without_Synthetic_Extension() {
	let Root = tempfile::tempdir().unwrap();

	let Data = Activate::Init_Data(Root.path(), Root.path(), None).unwrap();

	assert_eq!(Data["extensions"]["allExtensions"], serde_json::json!([]));

	assert_eq!(Data["extensions"]["myExtensions"], serde_json::json!([]));

	assert_eq!(Data["extensions"]["activationEvents"], serde_json::json!({}));
}

/// Proves `Activate::File_Uri` emits URI-shaped components on every host: a
/// rooted forward-slash `path` and a `file://` `external` URL.
#[test]
fn Activate_File_Uri_Emits_Forward_Slash_Uri_Components() {
	let Root = tempfile::tempdir().unwrap();

	let Dir = Root.path().join("Harness").join("Server");

	std::fs::create_dir_all(&Dir).unwrap();

	let Uri = Activate::File_Uri(&Dir);

	let Path_Text = Uri["path"].as_str().expect("path");

	let External = Uri["external"].as_str().expect("external");

	assert_eq!(Uri["scheme"], "file");

	assert_eq!(Uri["$mid"], 1);

	assert!(Path_Text.starts_with('/'), "URI path must be rooted: {Path_Text}");

	assert!(
		!Path_Text.contains('\\'),
		"URI path must use forward slashes: {Path_Text}"
	);

	assert!(
		External.starts_with("file://"),
		"external must be a file URL: {External}"
	);

	assert!(
		!External.contains('\\'),
		"external must use forward slashes: {External}"
	);
}

/// Proves `Activate::Extension_Description` refuses a missing manifest as
/// `Synthetic_Manifest_Missing` and invalid JSON as
/// `Synthetic_Manifest_Invalid`.
#[test]
fn Activate_Extension_Description_Refuses_Missing_Manifest() {
	let Root = tempfile::tempdir().unwrap();

	assert_eq!(
		Activate::Extension_Description(Root.path()).unwrap_err(),
		"Synthetic_Manifest_Missing"
	);

	std::fs::write(Root.path().join("package.json"), "not-json").unwrap();

	assert_eq!(
		Activate::Extension_Description(Root.path()).unwrap_err(),
		"Synthetic_Manifest_Invalid"
	);
}

/// Proves `Child::Guard::Stop` kills and reaps a process and is idempotent.
#[cfg(unix)]
#[test]
fn Child_Stop_Kills_And_Reaps_Process() {
	let Ok(Spawned) = Command::new("sleep")
		.arg("30")
		.stdin(Stdio::null())
		.stdout(Stdio::null())
		.stderr(Stdio::null())
		.spawn()
	else {
		return;
	};

	let PID = Spawned.id();

	let mut Guard = Child::Guard::New(Spawned);

	assert_eq!(Guard.ID(), Some(PID));

	assert!(Guard.Try_Wait().unwrap().is_none());

	Guard.Stop().unwrap();

	assert_eq!(Guard.ID(), None);

	assert!(
		!Command::new("kill")
			.args(["-0", &PID.to_string()])
			.stderr(Stdio::null())
			.status()
			.map(|Status| Status.success())
			.unwrap_or(false),
		"process {} survived Stop",
		PID
	);

	assert!(Guard.Stop().is_ok());
}

/// Proves `Child::Guard::Stop` kills descendants in the process group.
#[cfg(unix)]
#[test]
fn Child_Stop_Kills_Descendants_In_Process_Group() {
	use std::os::unix::process::CommandExt;

	let Root = tempfile::tempdir().unwrap();

	let PIDFile = Root.path().join("child.pid");

	let Script = format!("sleep 30 & echo $! > {}; wait", PIDFile.display());

	let Ok(Spawned) = Command::new("sh")
		.arg("-c")
		.arg(&Script)
		.stdin(Stdio::null())
		.stdout(Stdio::null())
		.stderr(Stdio::null())
		.process_group(0)
		.spawn()
	else {
		return;
	};

	let mut Guard = Child::Guard::New(Spawned);

	let Deadline =
		std::time::Instant::now() + std::time::Duration::from_secs(5);

	let Descendant = loop {
		if let Ok(Text) = std::fs::read_to_string(&PIDFile) {
			if let Ok(PID) = Text.trim().parse::<i32>() {
				break PID;
			}
		}

		if std::time::Instant::now() >= Deadline {
			panic!("descendant pid file was never written");
		}

		std::thread::sleep(std::time::Duration::from_millis(25));
	};

	assert!(
		Command::new("kill")
			.args(["-0", &Descendant.to_string()])
			.stderr(Stdio::null())
			.status()
			.map(|Status| Status.success())
			.unwrap_or(false),
		"descendant {} was not alive before Stop",
		Descendant
	);

	Guard.Stop().unwrap();

	std::thread::sleep(std::time::Duration::from_millis(100));

	assert!(
		!Command::new("kill")
			.args(["-0", &Descendant.to_string()])
			.stderr(Stdio::null())
			.status()
			.map(|Status| Status.success())
			.unwrap_or(false),
		"descendant {} survived Stop",
		Descendant
	);
}

/// Builds one serialized event row for store tests.
fn EventRow(Port:&str, PID:u32) -> serde_json::Value {
	serde_json::json!({
		"ArgsBytes": 1,
		"DurationMS": 1,
		"Error": false,
		"Flow": "flow",
		"PID": PID,
		"Port": Port,
		"ResultBytes": 1,
		"Stack": ["A"]
	})
}

/// Builds durable-store session metadata for tests.
fn EventMeta(Path:&str, Parser:&str) -> ::Events::Durable::Meta {
	::Events::Durable::Meta {
		Parser:Parser.to_string(),

		Path:Path.to_string(),

		Revision:"1".to_string(),
	}
}

/// Proves `Events::Merge` dedupes live rows, records the drain target session
/// and persists across reopen.
#[test]
fn Events_Merge_Into_Store_Dedupes_Live_Rows_And_Records_Target() {
	let Dir = tempfile::tempdir().unwrap();

	let File = Dir.path().join("Events.redb");

	let mut Store = ::Events::Durable::Store::Open(&File).unwrap();

	let Live = Store.Register(&EventMeta("pid:9", "probe")).unwrap();

	Store
		.Append(
			Live,
			&[::Events::Row::Struct::From_Value(&EventRow("Live", 9)).unwrap()],
		)
		.unwrap();

	let Drained = vec![(
		"ws://target/1".to_string(),
		serde_json::to_string(&vec![
			EventRow("Live", 9),
			EventRow("OnlyDrain", 9),
		])
		.unwrap(),
	)];

	Events::Merge(
		&mut Store,
		None,
		&vec!["ws://target/1".to_string()],
		&Drained,
	)
	.unwrap();

	assert_eq!(Store.Count_All(), 2);

	let Export = Store.Export().unwrap();

	let Ports:Vec<&str> =
		Export.iter().map(|Event| Event.Row.Port.as_str()).collect();

	assert_eq!(Ports, vec!["Live", "OnlyDrain"]);

	let Sessions = Store.Sessions();

	assert_eq!(Sessions.len(), 2);

	assert_eq!(Sessions[1].1.Path, "ws://target/1");

	assert_eq!(Sessions[1].1.Parser, "drain");

	assert_eq!(Store.Count(Sessions[1].0), 1);

	assert_eq!(::Events::Durable::Store::Open(&File).unwrap().Count_All(), 2);
}

/// Proves `Events::From_Store` exports the same JSON shape and keys as
/// `Events::Fn`.
#[test]
fn Events_Export_From_Store_Keeps_Events_JSON_Shape() {
	let Dir = tempfile::tempdir().unwrap();

	let mut Store =
		::Events::Durable::Store::Open(&Dir.path().join("Events.redb"))
			.unwrap();

	let Session = Store.Register(&EventMeta("ws://target/1", "drain")).unwrap();

	Store
		.Append(
			Session,
			&[
				::Events::Row::Struct::From_Value(&EventRow("A", 1)).unwrap(),
				::Events::Row::Struct::From_Value(&EventRow("B", 1)).unwrap(),
			],
		)
		.unwrap();

	let Context = Events::Context {
		Editor:Path::new("/editor"),

		Installed:3,

		Port:9229,

		ServerRoot:Path::new("/server"),

		Synthetic:None,

		WaterDir:Path::new("/water"),
	};

	let Target = vec!["ws://target/1".to_string()];

	let Value = Events::From_Store(&Context, &Target, &Store).unwrap();

	let Expected_Keys = [
		"counts",
		"drained",
		"editor",
		"environment",
		"events",
		"port",
		"serverRoot",
		"synthetic",
		"targets",
		"waterDir",
	];

	let Object = Value.as_object().unwrap();

	assert_eq!(Object.len(), Expected_Keys.len());

	for Key in Expected_Keys {
		assert!(Object.contains_key(Key), "missing key {}", Key);
	}

	assert_eq!(Value["events"].as_array().unwrap().len(), 2);

	assert_eq!(Value["events"][0]["Port"], "A");

	assert_eq!(Value["drained"].as_array().unwrap().len(), 1);

	assert_eq!(Value["drained"][0]["target"], "ws://target/1");

	assert_eq!(Value["targets"].as_array().unwrap().len(), 1);

	assert_eq!(
		Value,
		Events::Fn(
			&Context,
			&Target,
			&vec![(
				"ws://target/1".to_string(),
				serde_json::to_string(&vec![
					EventRow("A", 1),
					EventRow("B", 1)
				])
				.unwrap(),
			)]
		)
	);
}

/// Proves the live Unix-socket reader feeds rows into the durable store and
/// removes the socket on stop.
#[cfg(unix)]
#[tokio::test]
async fn Live_Socket_Reader_Feeds_Durable_Store() {
	use std::sync::{Arc, Mutex};

	use tokio::io::AsyncWriteExt;

	let Dir = tempfile::tempdir().unwrap();

	let Store = Arc::new(Mutex::new(
		::Events::Durable::Store::Open(&Dir.path().join("Events.redb"))
			.unwrap(),
	));

	let mut Guard = Live::Start(Dir.path(), Store.clone()).unwrap();

	let Socket = Live::Socket(Dir.path());

	let Meta = EventMeta("pid:11", "probe");

	let Row =
		::Events::Row::Struct::From_Value(&EventRow("Socket/A", 11)).unwrap();

	let Line = ::Events::Live::Encode(11, &Meta, &Row);

	let mut Stream = tokio::net::UnixStream::connect(&Socket).await.unwrap();

	Stream.write_all(Line.as_bytes()).await.unwrap();

	Stream.shutdown().await.unwrap();

	let Deadline =
		std::time::Instant::now() + std::time::Duration::from_secs(2);

	loop {
		if Store.lock().unwrap().Count_All() == 1 {
			break;
		}

		if std::time::Instant::now() >= Deadline {
			panic!("live socket row never reached the durable store");
		}

		tokio::time::sleep(std::time::Duration::from_millis(20)).await;
	}

	let Ledger = Store.lock().unwrap();

	assert_eq!(Ledger.Export().unwrap()[0].Row.Port, "Socket/A");

	assert_eq!(Ledger.Sessions()[0].1.Path, "pid:11");

	drop(Ledger);

	Guard.Stop();

	assert!(!Socket.exists());
}

/// Proves `Logs::Capture` copies ExtHost and server remote logs into the
/// harness directory.
#[test]
fn Logs_Capture_Copies_ExtHost_And_Server_Logs_Into_Harness() {
	let Root = tempfile::tempdir().unwrap();

	let LogsDir =
		Root.path().join("Harness").join("Server").join("User").join("logs");

	let Run = LogsDir.join("20260101T000000");

	std::fs::create_dir_all(&Run).unwrap();

	std::fs::write(LogsDir.join("remoteexthost.log"), "ext").unwrap();

	std::fs::write(Run.join("remoteagent.log"), "agent").unwrap();

	Logs::Capture(Root.path()).unwrap();

	let Harness = Root.path().join("Harness");

	assert_eq!(
		std::fs::read_to_string(Harness.join("ExtHost.log")).unwrap(),
		"ext"
	);

	assert_eq!(
		std::fs::read_to_string(Harness.join("Server.Remote.log")).unwrap(),
		"agent"
	);
}

/// Proves the supervisor opens the durable store under `WaterDir` and reports
/// the empty last mark on a fresh directory.
#[test]
fn Supervisor_Store_Open_Returns_Empty_Mark() {
	let Dir = tempfile::tempdir().unwrap();

	let (Store, Mark) =
		Supervisor::Store_Open(Dir.path()).expect("store opens");

	assert!(Mark.is_none());

	assert_eq!(Store.lock().unwrap().Count_All(), 0);

	assert!(Dir.path().join("Harness/Events.redb").is_file());
}

/// Proves `Supervisor::Store_Open` reports the last `(session, seq)` mark
/// after rows are appended and the store is reopened.
#[test]
fn Supervisor_Store_Open_Reports_Last_Mark_After_Append() {
	let Dir = tempfile::tempdir().unwrap();

	let (Store, Mark) =
		Supervisor::Store_Open(Dir.path()).expect("store opens");

	assert!(Mark.is_none());

	let Session = {
		let mut Ledger = Store.lock().unwrap();

		let Session =
			Ledger.Register(&EventMeta("ws://target/1", "probe")).unwrap();

		Ledger
			.Append(
				Session,
				&[::Events::Row::Struct::From_Value(&EventRow("A", 1))
					.unwrap()],
			)
			.unwrap();

		Session
	};

	drop(Store);

	let (Reopened, Mark) =
		Supervisor::Store_Open(Dir.path()).expect("store reopens");

	assert_eq!(Mark, Some((Session, 0)));

	assert_eq!(Reopened.lock().unwrap().Count_All(), 1);
}

/// Proves `Events::From_Store` exports the full durable ledger: every session
/// is grouped by its recorded path, including sessions not named in `Target`,
/// with matching `counts` and flattened `events`.
#[test]
fn Events_From_Store_Exports_Full_Ledger() {
	let Dir = tempfile::tempdir().unwrap();

	let mut Store =
		::Events::Durable::Store::Open(&Dir.path().join("Events.redb"))
			.unwrap();

	let TargetSession =
		Store.Register(&EventMeta("ws://target/1", "drain")).unwrap();

	let ExtraSession = Store.Register(&EventMeta("pid:11", "probe")).unwrap();

	Store
		.Append(
			TargetSession,
			&[
				::Events::Row::Struct::From_Value(&EventRow("A", 1)).unwrap(),
				::Events::Row::Struct::From_Value(&EventRow("B", 1)).unwrap(),
			],
		)
		.unwrap();

	Store
		.Append(
			ExtraSession,
			&[::Events::Row::Struct::From_Value(&EventRow("C", 11)).unwrap()],
		)
		.unwrap();

	let Context = Events::Context {
		Editor:Path::new("/editor"),

		Installed:0,

		Port:9229,

		ServerRoot:Path::new("/server"),

		Synthetic:None,

		WaterDir:Path::new("/water"),
	};

	let Target = vec!["ws://target/1".to_string()];

	let Value = Events::From_Store(&Context, &Target, &Store).unwrap();

	let Drained = Value["drained"].as_array().unwrap();

	assert_eq!(Drained.len(), 2);

	assert_eq!(Drained[0]["target"], "ws://target/1");

	assert_eq!(Drained[0]["count"], 2);

	assert_eq!(Drained[0]["events"].as_array().unwrap().len(), 2);

	assert_eq!(Drained[1]["target"], "pid:11");

	assert_eq!(Drained[1]["count"], 1);

	assert_eq!(Drained[1]["events"][0]["Port"], "C");

	assert_eq!(Value["events"].as_array().unwrap().len(), 3);

	assert_eq!(Value["counts"]["ws://target/1"], 2);

	assert_eq!(Value["counts"]["pid:11"], 1);

	assert_eq!(Value["targets"], serde_json::json!(["ws://target/1"]));
}
