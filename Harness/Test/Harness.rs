//! # WaterHarness::Test::Harness: offline harness tests
//!
//! ## What this is
//!
//! Tests for the live harness that do not need a running VS Code server:
//! argument validation, missing-editor refusal, port validation, launch
//! arguments, server entry selection, probe resolution, synthetic gating,
//! events JSON assembly and child cleanup.
//!
//! ## What it refuses
//!
//! - Any rule that does not hold: the test fails. The live run itself is not
//!   exercised here.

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

use WaterHarness::Harness::{
	self,
	Activate,
	Child,
	Environment,
	Events,
	ExtHost,
	Home,
	Launch,
	Live,
	Probe,
	Ready,
	Server,
	Synthetic,
	Validate,
};

fn EditorTree() -> tempfile::TempDir {
	let Root = tempfile::tempdir().unwrap();

	std::fs::create_dir_all(Root.path().join("src")).unwrap();

	std::fs::write(Root.path().join("package.json"), "{}").unwrap();

	Root
}

#[tokio::test]
async fn Port_Zero_Is_Refused_Before_Editor() {
	let Water = tempfile::tempdir().unwrap();

	let Missing = Water.path().join("no-editor-here");

	let Error = Harness::Fn(&Missing, Water.path(), 0).await.unwrap_err();

	assert_eq!(Error, "Port_Invalid");
}

#[tokio::test]
async fn Missing_Editor_Is_Refused() {
	let Water = tempfile::tempdir().unwrap();

	let Missing = Water.path().join("no-editor-here");

	let Error = Harness::Fn(&Missing, Water.path(), 9333).await.unwrap_err();

	assert_eq!(Error, "Editor_Missing");
}

#[tokio::test]
async fn Editor_Without_Package_Json_Is_Refused() {
	let Editor = tempfile::tempdir().unwrap();

	std::fs::create_dir_all(Editor.path().join("src")).unwrap();

	let Water = tempfile::tempdir().unwrap();

	let Error =
		Harness::Fn(Editor.path(), Water.path(), 9333).await.unwrap_err();

	assert_eq!(Error, "Editor_Package_Missing");
}

#[tokio::test]
async fn Editor_Without_Source_Is_Refused() {
	let Editor = tempfile::tempdir().unwrap();

	std::fs::write(Editor.path().join("package.json"), "{}").unwrap();

	let Water = tempfile::tempdir().unwrap();

	let Error =
		Harness::Fn(Editor.path(), Water.path(), 9333).await.unwrap_err();

	assert_eq!(Error, "Editor_Source_Missing");
}

#[tokio::test]
async fn WaterDir_That_Is_A_File_Is_Refused() {
	let Editor = EditorTree();

	let Parent = tempfile::tempdir().unwrap();

	let Water = Parent.path().join("not-a-directory");

	std::fs::write(&Water, "file").unwrap();

	let Error = Harness::Fn(Editor.path(), &Water, 9333).await.unwrap_err();

	assert_eq!(Error, "WaterDir_Invalid");
}

#[test]
fn Port_Validation_Accepts_Non_Zero() {
	assert_eq!(Validate::Port(0), Err("Port_Invalid".into()));

	assert!(Validate::Port(1).is_ok());

	assert!(Validate::Port(65535).is_ok());
}

#[test]
fn Editor_Validation_Accepts_A_Tree() {
	let Editor = EditorTree();

	assert!(Validate::Editor(Editor.path()).is_ok());

	assert_eq!(
		Validate::Editor(Path::new("/nonexistent-editor-xyz")),
		Err("Editor_Missing".into())
	);
}

#[test]
fn WaterDir_Validation_Refuses_Empty_Path() {
	assert_eq!(
		Validate::WaterDir(Path::new("")),
		Err("WaterDir_Invalid".into())
	);
}

#[test]
fn Launch_Arguments_Carry_Inspector_Extensions_And_Server_Flags() {
	let Settings = Launch::Settings {
		Entry:"serve.js".to_string(),

		ExtensionsDir:PathBuf::from("/server/extensions"),

		Environment:Vec::new(),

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

#[test]
fn Server_Root_Refuses_Missing_Tree() {
	let Rest = tempfile::tempdir().unwrap();

	assert_eq!(Server::Root(Rest.path()).unwrap_err(), "Server_Tree_Missing");
}

#[test]
fn Server_Target_Uses_Rest_Default_Layout() {
	let Target = Server::Target(Path::new("/rest"));

	assert!(Target.ends_with("Target/Microsoft/VSCode"));
}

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

#[test]
fn Home_Points_At_The_Water_Harness_Rest_And_Land_Probe() {
	assert!(Home::Root().ends_with("Element/Water/Harness"));

	assert!(Home::Rest().ends_with("Element/Rest"));

	assert!(Home::Land().ends_with("Land"));

	assert!(Home::Probe().ends_with("Target/debug/probe.node"));
}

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
		LandProbe.to_string_lossy()
	);

	std::fs::write(Root.path().join("probe.node"), "x").unwrap();

	assert_eq!(
		Probe::Resolve_With(Root.path(), "", &LandProbe).unwrap(),
		Root.path().join("probe.node").to_string_lossy()
	);

	let Debug = tempfile::tempdir().unwrap();

	std::fs::create_dir_all(Debug.path().join("debug")).unwrap();

	std::fs::write(Debug.path().join("debug/probe.node"), "x").unwrap();

	assert_eq!(
		Probe::Resolve_With(Debug.path(), "", &LandProbe).unwrap(),
		Debug.path().join("debug/probe.node").to_string_lossy()
	);
}

#[test]
fn Probe_Candidates_Include_Land_Target_Debug_Probe() {
	let Root = tempfile::tempdir().unwrap();

	let Candidates = Probe::Candidates(Root.path());

	assert_eq!(Candidates[0], Root.path().join("probe.node"));

	assert_eq!(Candidates[1], Root.path().join("debug/probe.node"));

	assert!(Candidates[2].ends_with("Target/debug/probe.node"));
}

#[test]
fn Synthetic_Is_Noop_Without_Schema_And_Refuses_Missing_Dictionary() {
	let Water = tempfile::tempdir().unwrap();

	let ServerRoot = tempfile::tempdir().unwrap();

	assert!(
		Synthetic::Prepare(Water.path(), ServerRoot.path()).unwrap().is_none()
	);

	std::fs::write(Water.path().join("schema.json"), "{}").unwrap();

	assert_eq!(
		Synthetic::Prepare(Water.path(), ServerRoot.path()).unwrap_err(),
		"Dictionary_Missing"
	);
}

#[test]
fn Environment_Directory_Is_Under_Water_Dir() {
	let Root = Path::new("/water");

	assert_eq!(
		Environment::Directory(Root),
		PathBuf::from("/water/Harness/Environment/production")
	);
}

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

	assert_eq!(Value["events"].as_array().unwrap().len(), 4);

	assert_eq!(Value["events"][0]["Port"], "A");

	assert_eq!(Value["events"][2]["error"], "boom");

	assert_eq!(Value["events"][3], "not-json");
}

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

#[test]
fn ExtHost_Disables_Stub_Vsda_But_Keeps_Real_Module() {
	let Root = tempfile::tempdir().unwrap();

	let Vsda = Root.path().join("node_modules/vsda");

	std::fs::create_dir_all(&Vsda).unwrap();

	std::fs::write(Vsda.join("index.js"), "console.log('hello')\n").unwrap();

	ExtHost::Disable_Stub_Vsda(Root.path()).unwrap();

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

	ExtHost::Disable_Stub_Vsda(Real.path()).unwrap();

	assert!(RealVsda.is_dir());
}

#[test]
fn ExtHost_Frame_Encodes_Control_Header_And_Body() {
	let Frame = ExtHost::Frame(2, b"hi");

	assert_eq!(Frame.len(), 13 + 2);

	assert_eq!(Frame[0], 2);

	assert_eq!(&Frame[1..9], &[0u8; 8]);

	assert_eq!(
		u32::from_be_bytes([Frame[9], Frame[10], Frame[11], Frame[12]]),
		2
	);

	assert_eq!(&Frame[13..], b"hi");

	let Control = ExtHost::Control_Frame(r#"{"type":"auth"}"#);

	assert_eq!(Control[0], 2);

	assert_eq!(&Control[13..], br#"{"type":"auth"}"#);
}

#[test]
fn Ready_Filter_Keeps_Node_Target_With_Debugger_Urls() {
	let Value = serde_json::json!([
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
	]);

	assert_eq!(
		Ready::Filter(&Value),
		vec![
			"ws://127.0.0.1:9229/devtools/page/1".to_string(),
			"ws://127.0.0.1:9230/devtools/page/5".to_string()
		]
	);
}

#[tokio::test]
async fn Ready_Target_Fetches_And_Filters_Json_List() {
	use tokio::io::{AsyncReadExt, AsyncWriteExt};

	let Listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();

	let Address = Listener.local_addr().unwrap();

	let Server = tokio::spawn(async move {
		let (mut Socket, _) = Listener.accept().await.unwrap();

		let mut Buffer = [0u8; 2048];

		let _ = Socket.read(&mut Buffer).await.unwrap();

		let Body = r#"[{"id":"1","type":"node","webSocketDebuggerUrl":"ws://127.0.0.1:9999/devtools/page/1"},{"id":"2","type":"page","webSocketDebuggerUrl":"ws://127.0.0.1:9999/devtools/page/2"}]"#;

		let Response = format!(
			"HTTP/1.1 200 OK\r\nContent-Type: \
			 application/json\r\nContent-Length: {}\r\nConnection: \
			 close\r\n\r\n{}",
			Body.len(),
			Body
		);

		Socket.write_all(Response.as_bytes()).await.unwrap();

		Socket.shutdown().await.unwrap();
	});

	let URLs = Ready::Target(&Address.to_string()).await.unwrap();

	assert_eq!(URLs, vec!["ws://127.0.0.1:9999/devtools/page/1".to_string()]);

	Server.await.unwrap();
}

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

	let Reply = Activate::Rpc_Reply_Json(4, &serde_json::json!(null));

	assert_eq!(Reply[0], Activate::Reply);

	assert_eq!(u32::from_be_bytes([Reply[1], Reply[2], Reply[3], Reply[4]]), 4);

	assert_eq!(&Reply[9..], b"null");

	assert_eq!(
		Activate::Reply_For("$initializeExtensionStorage"),
		serde_json::json!(null)
	);

	assert_eq!(Activate::Reply_For("$checkExists"), serde_json::json!(false));

	assert_eq!(Activate::Reply_For("$getKeys"), serde_json::json!([]));

	assert_eq!(Activate::Reply_For("$anythingElse"), serde_json::json!(null));
}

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

#[test]
fn Activate_Init_Data_Carries_Synthetic_Extension_And_Activation() {
	let Root = tempfile::tempdir().unwrap();

	let Extension = Root.path().join("extensions/water-probe");

	std::fs::create_dir_all(&Extension).unwrap();

	std::fs::write(
		Extension.join("package.json"),

		r#"{"name":"water-probe","publisher":"water","main":"./extension.js","activationEvents":["*"],"version":"0.1.0"}"#,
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

#[test]
fn Activate_Init_Data_Is_Empty_Without_Synthetic_Extension() {
	let Root = tempfile::tempdir().unwrap();

	let Data = Activate::Init_Data(Root.path(), Root.path(), None).unwrap();

	assert_eq!(Data["extensions"]["allExtensions"], serde_json::json!([]));

	assert_eq!(Data["extensions"]["myExtensions"], serde_json::json!([]));

	assert_eq!(Data["extensions"]["activationEvents"], serde_json::json!({}));
}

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

	assert_eq!(Guard.Id(), Some(PID));

	assert!(Guard.Try_Wait().unwrap().is_none());

	Guard.Stop().unwrap();

	assert_eq!(Guard.Id(), None);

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

fn EventMeta(Path:&str, Parser:&str) -> ::Events::Durable::Meta {
	::Events::Durable::Meta {
		Parser:Parser.to_string(),

		Path:Path.to_string(),

		Revision:"1".to_string(),
	}
}

#[test]
fn Events_Merge_Into_Store_Dedupes_Live_Rows_And_Records_Target() {
	let Dir = tempfile::tempdir().unwrap();

	let File = Dir.path().join("events.redb");

	let mut Store = ::Events::Durable::Store::Open(&File).unwrap();

	let Live = Store.Register(&EventMeta("pid:9", "probe")).unwrap();

	Store
		.Append(
			Live,
			&[::Events::Row::Struct::From_Value(&EventRow("Live", 9)).unwrap()],
		)
		.unwrap();

	let Target = vec!["ws://target/1".to_string()];

	let Drained = vec![(
		"ws://target/1".to_string(),
		serde_json::to_string(&vec![
			EventRow("Live", 9),
			EventRow("OnlyDrain", 9),
		])
		.unwrap(),
	)];

	Events::Merge(&mut Store, None, &Target, &Drained).unwrap();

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

	let Reopened = ::Events::Durable::Store::Open(&File).unwrap();

	assert_eq!(Reopened.Count_All(), 2);
}

#[test]
fn Events_Export_From_Store_Keeps_Events_Json_Shape() {
	let Dir = tempfile::tempdir().unwrap();

	let mut Store =
		::Events::Durable::Store::Open(&Dir.path().join("events.redb"))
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

	let Drained = vec![(
		"ws://target/1".to_string(),
		serde_json::to_string(&vec![EventRow("A", 1), EventRow("B", 1)])
			.unwrap(),
	)];

	let Direct = Events::Fn(&Context, &Target, &Drained);

	assert_eq!(Value, Direct);
}

#[cfg(unix)]
#[tokio::test]
async fn Live_Socket_Reader_Feeds_Durable_Store() {
	use std::sync::{Arc, Mutex};

	use tokio::io::AsyncWriteExt;

	let Dir = tempfile::tempdir().unwrap();

	let Store = Arc::new(Mutex::new(
		::Events::Durable::Store::Open(&Dir.path().join("events.redb"))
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

	let Export = Ledger.Export().unwrap();

	assert_eq!(Export[0].Row.Port, "Socket/A");

	assert_eq!(Ledger.Sessions()[0].1.Path, "pid:11");

	drop(Ledger);

	Guard.Stop();

	assert!(!Socket.exists());
}
