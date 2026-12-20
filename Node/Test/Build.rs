//! # Node::Test::Build: patch content, validation refusals, scratch apply/cleanup
//!
//! ## Contract
//!
//! - `Sources() -> (String, String)`: reads `lib/internal/bootstrap/realm.js`
//!   and `lib/internal/process/pre_execution.js` from the local Node checkout
//!   when `configure` and both files exist and do not already contain the
//!   surveyor patch, otherwise returns the logged `Assets/*.log` fallbacks.
//! - Proves `Patch/Node.patch` declares the `surveyor` builtin
//!   (`WATER_PROBE_PATH`, `process.dlopen`, realm entry, `setupSurveyor`, the
//!   `lib/surveyor.js` file and both hunks).
//! - Proves `Patch/Native.patch` declares the `water_hook.h` header and the
//!   five libuv hook call sites (`Libuv/fs/open`, `Libuv/process_wrap/spawn`,
//!   `Libuv/spawn_sync/spawn`, `Libuv/pipe_wrap/open`,
//!   `Libuv/tcp_wrap/connect`), has newline-separated diff sections, and
//!   applies via git2 to a scratch copy of the Node source files.
//! - Proves `Node::Build::Fn` refuses a checkout without `configure`
//!   (`Repo_Invalid`) and a missing patch (`Patch_Missing`).
//! - Proves the patch applies via git2 to a scratch repository, `Reset` leaves
//!   the untracked `lib/surveyor.js` behind, `Clean` removes it, and a failing
//!   `./configure` still resets the checkout and cleans the untracked file.
//!
//! ## Limits
//!
//! - The local Node checkout is used only when present; otherwise fixture files
//!   come from the `Assets/` logs. The `Native.patch` scratch apply test needs
//!   the checkout's `src/*.cc` files and returns early when they are absent.
//! - Never runs a successful `make` or `make install`: the build path stops at
//!   `Configure_Failed`.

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

/// The `Patch/Node.patch` file beside this crate.
fn Patch() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("Patch/Node.patch")
}

/// The `Patch/Native.patch` file beside this crate.
fn Native_Patch() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("Patch/Native.patch")
}

/// The local Node checkout the fixture sources are read from.
fn Node() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../../../Dependency/Development/Dependency/node")
}

/// Writes `Text` to `Rel` under `Dir`, creating parent directories.
fn Write(Dir:&Path, Rel:&str, Text:&str) {
	let Target = Dir.join(Rel);

	if let Some(Parent) = Target.parent() {
		std::fs::create_dir_all(Parent).expect("create parent");
	}

	std::fs::write(&Target, Text).expect("write fixture file");
}

/// `Count` filler comment lines, used to position the logged hunks.
fn Filler(Count:usize) -> String {
	(0..Count).map(|Index| format!("// filler {}\n", Index)).collect()
}

/// Logged `lib/internal/bootstrap/realm.js` hunk used when the checkout is
/// absent.
const FALLBACK_REALM:&str = include_str!("Assets/Realm.log");

/// Logged start of the `lib/internal/process/pre_execution.js` hunk.
const FALLBACK_EXECUTION_SETUP:&str = include_str!("Assets/ExecutionSetup.log");

/// Logged tail of the `lib/internal/process/pre_execution.js` hunk.
const FALLBACK_EXECUTION_TAIL:&str = include_str!("Assets/ExecutionTail.log");

/// A `./configure` stand-in that fails, so the build stops at
/// `Configure_Failed`.
const CONFIGURE:&str = include_str!("Assets/Configure.log");

/// The logged realm source placed after 212 filler lines.
fn Fallback_Realm() -> String {
	let mut Text = Filler(212);

	Text.push_str(FALLBACK_REALM);

	Text
}

/// The logged `pre_execution.js` source with its setup and tail around filler
/// lines.
fn Fallback_Execution() -> String {
	let mut Text = Filler(91);

	Text.push_str(FALLBACK_EXECUTION_SETUP);

	Text.push_str(&Filler(396));

	Text.push_str(FALLBACK_EXECUTION_TAIL);

	Text
}

/// The real unpatched `realm.js` and `pre_execution.js` from the Node
/// checkout, or the logged fallbacks when the checkout is absent or already
/// carries the surveyor patch (so the scratch apply test still starts from an
/// unpatched tree).
fn Sources() -> (String, String) {
	let Checkout = Node();

	let Realm = Checkout.join("lib/internal/bootstrap/realm.js");

	let Execution = Checkout.join("lib/internal/process/pre_execution.js");

	if Checkout.join("configure").is_file()
		&& Realm.is_file()
		&& Execution.is_file()
	{
		let Realm_Text = std::fs::read_to_string(&Realm).expect("read realm");

		let Execution_Text =
			std::fs::read_to_string(&Execution).expect("read pre_execution");

		if !Realm_Text.contains("['surveyor', true, null]")
			&& !Execution_Text.contains("setupSurveyor")
		{
			return (Realm_Text, Execution_Text);
		}
	}

	(Fallback_Realm(), Fallback_Execution())
}

/// Initialises a git repository at `Dir` and commits `Files` as `fixture`.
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

		let Sig =
			git2::Signature::now("Water", "water@editor.land").expect("sig");

		Repo.commit(Some("HEAD"), &Sig, &Sig, "fixture", &Tree, &[])
			.expect("commit");
	}
}

/// Writes and commits a scratch Node checkout with `Configure` as an
/// executable `configure`; returns the realm and execution texts.
fn Fixture(Dir:&Path, Configure:&str) -> (String, String) {
	let (Realm, Execution) = Sources();

	Write(Dir, "lib/internal/bootstrap/realm.js", &Realm);
	Write(Dir, "lib/internal/process/pre_execution.js", &Execution);
	Write(Dir, "configure", Configure);

	#[cfg(unix)]
	{
		use std::os::unix::fs::PermissionsExt;

		let ConfigurePath = Dir.join("configure");

		let mut Permissions =
			std::fs::metadata(&ConfigurePath).expect("metadata").permissions();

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

/// Proves the patch text declares the `surveyor` builtin, the probe load, the
/// realm policy entry and both file hunks.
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

/// Proves `Node::Build::Fn` refuses a directory without `configure` as
/// `Repo_Invalid`.
#[test]
fn Build_Refuses_Checkout_Without_Configure() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Prefix = Root.path().join("prefix");

	let Result = Node::Build::Fn(Root.path(), &Patch(), &Prefix);

	assert_eq!(Result, Err("Repo_Invalid".to_string()));
}

/// Proves `Node::Build::Fn` refuses a missing patch as `Patch_Missing` once
/// `configure` is present.
#[test]
fn Build_Refuses_Missing_Patch_On_Configure_Fixture() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Repo = Root.path().join("node");

	std::fs::create_dir_all(&Repo).expect("create repo");

	Write(&Repo, "configure", CONFIGURE);

	Commit(&Repo, &[("configure", CONFIGURE)]);

	let Missing = Root.path().join("missing.patch");

	let Prefix = Root.path().join("prefix");

	let Result = Node::Build::Fn(&Repo, &Missing, &Prefix);

	assert_eq!(Result, Err("Patch_Missing".to_string()));
}

/// Proves the patch applies with git2, `Reset` leaves `lib/surveyor.js`
/// untracked, and `Clean` removes it.
#[test]
fn Patch_Applies_To_Scratch_Copy_And_Clean_Removes_Surveyor() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Repo = Root.path().join("node");

	let (Realm, Execution) = Fixture(&Repo, CONFIGURE);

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
		std::fs::read_to_string(
			Repo.join("lib/internal/process/pre_execution.js")
		)
		.expect("read reset pre_execution"),

		Execution
	);

	Node::Build::Clean(&Repo);

	assert!(!Surveyor.is_file(), "Clean must remove untracked lib/surveyor.js");
}

/// Proves a failing `./configure` returns `Configure_Failed` and still resets
/// the checkout and removes `lib/surveyor.js`.
#[test]
fn Build_Failure_Resets_Checkout_And_Cleans_Untracked_File() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Repo = Root.path().join("node");

	let (Realm, Execution) = Fixture(&Repo, CONFIGURE);

	let Prefix = Root.path().join("prefix");

	let Result = Node::Build::Fn(&Repo, &Patch(), &Prefix);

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
		std::fs::read_to_string(
			Repo.join("lib/internal/process/pre_execution.js")
		)
		.expect("read pre_execution"),

		Execution
	);
}

/// Copies the Node C++ sources touched by `Patch/Native.patch` into a scratch
/// repository; returns `false` when the local checkout is absent.
fn Native_Fixture(Dir:&Path) -> bool {

	let Checkout = Node();

	let Files = [
		"src/node_file.cc",

		"src/process_wrap.cc",

		"src/spawn_sync.cc",

		"src/pipe_wrap.cc",

		"src/tcp_wrap.cc",
	];

	let mut Committed:Vec<(&str, String)> = Vec::new();

	for Rel in Files {
		let Source = Checkout.join(Rel);

		if !Source.is_file() {
			return false;
		}

		let Text = std::fs::read_to_string(&Source).expect("read node source");

		Write(Dir, Rel, &Text);

		Committed.push((Rel, Text));
	}

	let Pairs:Vec<(&str, &str)> =
		Committed.iter().map(|(Rel, Text)| (*Rel, Text.as_str())).collect();

	Commit(Dir, &Pairs);

	true
}

/// Proves `Patch/Native.patch` declares the `water_hook.h` header and the five
/// libuv call sites, and that every diff section starts on its own line.
#[test]
fn Native_Patch_Declares_Libuv_Hooks_And_Separated_Sections() {

	let Text =
		std::fs::read_to_string(Native_Patch()).expect("read native patch");

	assert!(
		Text.contains("+++ b/src/water_hook.h"),

		"native patch lacks water_hook.h header"
	);

	assert!(
		Text.contains("namespace water_hook"),

		"native patch lacks water_hook namespace"
	);

	assert!(
		Text.contains("dlsym(RTLD_DEFAULT, \"WaterNativeRecord\")"),

		"native patch lacks WaterNativeRecord lookup"
	);

	for Marker in [
		"Libuv/fs/open",

		"Libuv/process_wrap/spawn",

		"Libuv/spawn_sync/spawn",

		"Libuv/pipe_wrap/open",

		"Libuv/tcp_wrap/connect",
	] {
		assert!(Text.contains(Marker), "native patch lacks {Marker}");
	}

	for Source in [
		"src/node_file.cc",

		"src/process_wrap.cc",

		"src/spawn_sync.cc",

		"src/pipe_wrap.cc",

		"src/tcp_wrap.cc",
	] {
		assert!(
			Text.contains(&format!("+++ b/{Source}")),

			"native patch lacks {Source} section"
		);
	}

	let Diffs =
		Text.lines().filter(|Line| Line.starts_with("diff --git ")).count();

	assert_eq!(
		Diffs, 6,

		"native patch must have six diff sections (header + five call sites)"
	);

	for Line in Text.lines() {
		assert!(
			!(Line.contains("diff --git ") && !Line.starts_with("diff --git ")),

			"diff header is not newline separated: {Line}"
		);
	}

	assert!(Text.ends_with('\n'), "native patch must end with a newline");
}

/// Proves `Patch/Native.patch` applies with git2 to a scratch copy of the Node
/// C++ sources and installs every hook call site.
#[test]
fn Native_Patch_Applies_To_Scratch_Copy() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Repo = Root.path().join("node");

	if !Native_Fixture(&Repo) {
		return;
	}

	Water::Node::Apply(&Repo, &Native_Patch()).expect("apply native patch");

	let Header = std::fs::read_to_string(Repo.join("src/water_hook.h"))
		.expect("read water_hook.h");

	assert!(
		Header.contains("WaterNativeRecord"),

		"water_hook.h does not call WaterNativeRecord"
	);

	for (File, Marker) in [
		("src/node_file.cc", "Libuv/fs/open"),

		("src/process_wrap.cc", "Libuv/process_wrap/spawn"),

		("src/spawn_sync.cc", "Libuv/spawn_sync/spawn"),

		("src/pipe_wrap.cc", "Libuv/pipe_wrap/open"),

		("src/tcp_wrap.cc", "Libuv/tcp_wrap/connect"),
	] {
		let Text = std::fs::read_to_string(Repo.join(File))
			.unwrap_or_else(|Error| panic!("read {File}: {Error}"));

		assert!(
			Text.contains("#include \"water_hook.h\""),

			"{File} does not include water_hook.h"
		);

		assert!(Text.contains(Marker), "{File} lacks {Marker}");
	}
}

/// Keeps the `TempDir` import used under every configuration.
#[allow(dead_code)]
fn _Unused(_:TempDir) {}
