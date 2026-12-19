//! # WaterNode::Test::Build: patch content, validation refusals, scratch apply/cleanup
//!
//! ## What this is
//!
//! Fixture-based tests for the Node build path: the patch declares the
//! `surveyor` builtin (`WATER_PROBE_PATH`, `process.dlopen`, realm entry);
//! `Build::Fn` refuses a checkout without `configure` and a missing patch; the
//! patch applies via git2 to a scratch repository built from the current Node
//! checkout files; `Reset` leaves the untracked `lib/surveyor.js` behind and
//! `Clean` removes it; a failing `./configure` still resets and cleans.
//!
//! ## What it refuses
//!
//! - A missing patch marker, wrong refusal code, dirty checkout after build
//!   failure, or leftover `lib/surveyor.js`: the test fails.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

use std::path::{Path, PathBuf};

use tempfile::TempDir;

fn Patch() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("Patch/Node.patch")
}

fn Node() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../../../Dependency/Development/Dependency/node")
}

fn Write(Dir:&Path, Rel:&str, Text:&str) {
	let Target = Dir.join(Rel);

	if let Some(Parent) = Target.parent() {
		std::fs::create_dir_all(Parent).expect("create parent");
	}

	std::fs::write(&Target, Text).expect("write fixture file");
}

fn Filler(Count:usize) -> String {
	(0..Count).map(|Index| format!("// filler {}\n", Index)).collect()
}

fn Fallback_Realm() -> String {
	let mut Text = Filler(212);

	Text.push_str("  ['sqlite', true, null],\n");
	Text.push_str("  ['quic', true, '--experimental-quic'],\n");
	Text.push_str("  ['stream/iter', false, '--experimental-stream-iter'],\n");
	Text.push_str("  ['test', true, null],\n");
	Text.push_str("  ['test/reporters', true, null],\n");
	Text.push_str("  ['vfs', true, '--experimental-vfs'],\n");
	Text.push_str("];\n");

	Text
}

fn Fallback_Execution() -> String {
	let mut Text = Filler(91);

	Text.push_str("  setupNavigator();\n");
	Text.push_str("  setupWarningHandler();\n");
	Text.push_str("  setupOptionGatedBuiltins();\n");
	Text.push_str("  setupWebStorage();\n");
	Text.push_str("  removeWebWorkersIfDisabled();\n");
	Text.push_str("  setupEventsource();\n");

	Text.push_str(&Filler(396));

	Text.push_str("  BuiltinModule.allowOptionGatedBuiltins(getOptionValue);\n");
	Text.push_str("}\n");
	Text.push_str("\n");
	Text.push_str("function setupWebStorage() {\n");
	Text.push_str("  if (getEmbedderOptions().noBrowserGlobals ||\n");
	Text.push_str("      !getOptionValue('--experimental-webstorage')) {\n");

	Text
}

fn Sources() -> (String, String) {
	let Checkout = Node();

	let Realm = Checkout.join("lib/internal/bootstrap/realm.js");

	let Execution = Checkout.join("lib/internal/process/pre_execution.js");

	if Checkout.join("configure").is_file() && Realm.is_file() && Execution.is_file() {
		return (
			std::fs::read_to_string(&Realm).expect("read realm"),
			std::fs::read_to_string(&Execution).expect("read pre_execution"),
		);
	}

	(Fallback_Realm(), Fallback_Execution())
}

fn Commit(Dir:&Path, Files:&[(&str, &str)]) {
	let Repo = git2::Repository::init(Dir).expect("init repo");

	{
		let mut Index = Repo.index().expect("index");

		for (Rel, _) in Files {
			Index.add_path(Path::new(Rel)).expect("add path");
		}

		Index.write().expect("write index");

		let TreeId = Index.write_tree().expect("write tree");

		let Tree = Repo.find_tree(TreeId).expect("find tree");

		let Sig = git2::Signature::now("Water", "water@editor.land").expect("sig");

		Repo.commit(Some("HEAD"), &Sig, &Sig, "fixture", &Tree, &[])
			.expect("commit");
	}
}

fn Fixture(Dir:&Path, Configure:&str) -> (String, String) {
	let (Realm, Execution) = Sources();

	Write(Dir, "lib/internal/bootstrap/realm.js", &Realm);
	Write(Dir, "lib/internal/process/pre_execution.js", &Execution);
	Write(Dir, "configure", Configure);

	#[cfg(unix)]
	{
		use std::os::unix::fs::PermissionsExt;

		let ConfigurePath = Dir.join("configure");

		let mut Permissions = std::fs::metadata(&ConfigurePath)
			.expect("metadata")
			.permissions();

		Permissions.set_mode(0o755);

		std::fs::set_permissions(&ConfigurePath, Permissions)
			.expect("chmod configure");
	}

	Commit(
		Dir,
		&[
			("configure", Configure),
			("lib/internal/bootstrap/realm.js", &Realm),
			("lib/internal/process/pre_execution.js", &Execution),
		],
	);

	(Realm, Execution)
}

#[test]
fn Patch_Declares_Surveyor_Realm_And_Probe_Entry() {
	let Text = std::fs::read_to_string(Patch()).expect("read patch");

	assert!(Text.contains("surveyor"), "patch lacks surveyor builtin");
	assert!(
		Text.contains("WATER_PROBE_PATH"),
		"patch lacks WATER_PROBE_PATH gate"
	);
	assert!(
		Text.contains("process.dlopen"),
		"patch lacks process.dlopen probe load"
	);
	assert!(
		Text.contains("['surveyor', true, null]"),
		"patch lacks realm policy entry"
	);
	assert!(
		Text.contains("lib/internal/bootstrap/realm.js"),
		"patch lacks realm.js hunk"
	);
	assert!(
		Text.contains("lib/internal/process/pre_execution.js"),
		"patch lacks pre_execution.js hunk"
	);
	assert!(Text.contains("lib/surveyor.js"), "patch lacks surveyor.js");
	assert!(Text.contains("setupSurveyor"), "patch lacks setupSurveyor");
}

#[test]
fn Build_Refuses_Checkout_Without_Configure() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Prefix = Root.path().join("prefix");

	let Result = WaterNode::Build::Fn(Root.path(), &Patch(), &Prefix);

	assert_eq!(Result, Err("Repo_Invalid".to_string()));
}

#[test]
fn Build_Refuses_Missing_Patch_On_Configure_Fixture() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Repo = Root.path().join("node");

	std::fs::create_dir_all(&Repo).expect("create repo");

	Write(&Repo, "configure", "#!/bin/sh\nexit 1\n");

	Commit(&Repo, &[("configure", "#!/bin/sh\nexit 1\n")]);

	let Missing = Root.path().join("missing.patch");

	let Prefix = Root.path().join("prefix");

	let Result = WaterNode::Build::Fn(&Repo, &Missing, &Prefix);

	assert_eq!(Result, Err("Patch_Missing".to_string()));
}

#[test]
fn Patch_Applies_To_Scratch_Copy_And_Clean_Removes_Surveyor() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Repo = Root.path().join("node");

	let (Realm, Execution) = Fixture(&Repo, "#!/bin/sh\nexit 1\n");

	Water::Node::Apply(&Repo, &Patch()).expect("apply patch");

	let Surveyor = Repo.join("lib/surveyor.js");

	assert!(Surveyor.is_file(), "patch did not create lib/surveyor.js");

	let PatchedRealm =
		std::fs::read_to_string(Repo.join("lib/internal/bootstrap/realm.js"))
			.expect("read patched realm");

	assert!(
		PatchedRealm.contains("['surveyor', true, null]"),
		"realm entry missing after apply"
	);

	let PatchedExecution = std::fs::read_to_string(
		Repo.join("lib/internal/process/pre_execution.js"),
	)
	.expect("read patched pre_execution");

	assert!(
		PatchedExecution.contains("setupSurveyor();"),
		"pre_execution call missing after apply"
	);

	let SurveyorText =
		std::fs::read_to_string(&Surveyor).expect("read surveyor.js");

	assert!(SurveyorText.contains("process.dlopen(module, probePath)"));

	Water::Node::Reset(&Repo).expect("reset checkout");

	assert!(
		Surveyor.is_file(),
		"Reset must leave untracked lib/surveyor.js behind"
	);

	assert_eq!(
		std::fs::read_to_string(Repo.join("lib/internal/bootstrap/realm.js"))
			.expect("read reset realm"),
		Realm
	);

	assert_eq!(
		std::fs::read_to_string(Repo.join("lib/internal/process/pre_execution.js"))
			.expect("read reset pre_execution"),
		Execution
	);

	WaterNode::Build::Clean(&Repo);

	assert!(
		!Surveyor.is_file(),
		"Clean must remove untracked lib/surveyor.js"
	);
}

#[test]
fn Build_Failure_Resets_Checkout_And_Cleans_Untracked_File() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Repo = Root.path().join("node");

	let (Realm, Execution) = Fixture(&Repo, "#!/bin/sh\nexit 1\n");

	let Prefix = Root.path().join("prefix");

	let Result = WaterNode::Build::Fn(&Repo, &Patch(), &Prefix);

	assert_eq!(Result, Err("Configure_Failed".to_string()));

	assert!(
		!Repo.join("lib/surveyor.js").is_file(),
		"failed build left lib/surveyor.js behind"
	);

	assert_eq!(
		std::fs::read_to_string(Repo.join("lib/internal/bootstrap/realm.js"))
			.expect("read realm"),
		Realm
	);

	assert_eq!(
		std::fs::read_to_string(Repo.join("lib/internal/process/pre_execution.js"))
			.expect("read pre_execution"),
		Execution
	);
}

#[allow(dead_code)]
fn _Unused(_:TempDir) {}
