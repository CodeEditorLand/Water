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
	Child,
	Environment,
	Events,
	Home,
	Launch,
	Probe,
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
fn Launch_Arguments_Carry_Inspector_And_Extensions_Flag() {
	let Args = Launch::Arguments(9333, "serve.js");

	assert_eq!(
		Args,
		vec![
			"--inspect=127.0.0.1:9333".to_string(),
			"serve.js".to_string(),
			"--inspect-extensions".to_string()
		]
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
fn Home_Points_At_The_Water_Harness_And_Rest() {
	assert!(Home::Root().ends_with("Element/Water/Harness"));

	assert!(Home::Rest().ends_with("Element/Rest"));
}

#[test]
fn Probe_Resolve_Prefers_Given_Then_Water_Dir() {
	let Root = tempfile::tempdir().unwrap();

	assert_eq!(Probe::Resolve(Root.path(), "  "), Err("Probe_Missing".into()));

	assert_eq!(
		Probe::Resolve(Root.path(), " /abs/probe.node ").unwrap(),
		"/abs/probe.node"
	);

	std::fs::write(Root.path().join("probe.node"), "x").unwrap();

	assert_eq!(
		Probe::Resolve(Root.path(), "").unwrap(),
		Root.path().join("probe.node").to_string_lossy()
	);

	let Debug = tempfile::tempdir().unwrap();

	std::fs::create_dir_all(Debug.path().join("debug")).unwrap();

	std::fs::write(Debug.path().join("debug/probe.node"), "x").unwrap();

	assert_eq!(
		Probe::Resolve(Debug.path(), "").unwrap(),
		Debug.path().join("debug/probe.node").to_string_lossy()
	);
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

	let Targets = vec!["ws://127.0.0.1:9333/devtools/page/1".to_string()];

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

	let Value = Events::Fn(&Context, &Targets, &Drained);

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

	let Pid = Spawned.id();

	let mut Guard = Child::Guard::New(Spawned);

	assert_eq!(Guard.Id(), Some(Pid));

	assert!(Guard.Try_Wait().unwrap().is_none());

	Guard.Stop().unwrap();

	assert_eq!(Guard.Id(), None);

	assert!(
		!Command::new("kill")
			.args(["-0", &Pid.to_string()])
			.stderr(Stdio::null())
			.status()
			.map(|Status| Status.success())
			.unwrap_or(false),
		"process {} survived Stop",
		Pid
	);

	assert!(Guard.Stop().is_ok());
}
