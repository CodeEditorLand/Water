//! Fixture tests: synthetic Editor tree, wrapper chain, observed stack,
//! permutation invariance and malformed events refusal.

use std::{
	fs,
	path::{Path, PathBuf},
};

use serde_json::Value;

fn Fixture(Name:&str) -> String {
	let Path =
		Path::new(env!("CARGO_MANIFEST_DIR")).join("Test/Fixtures").join(Name);

	fs::read_to_string(&Path)
		.unwrap_or_else(|Error| panic!("fixture {}: {Error}", Path.display()))
}

fn Editor(Root:&Path) -> PathBuf {
	let Editor = Root.join("Editor");

	let Common = Editor.join("src/vs/workbench/api/common");

	fs::create_dir_all(&Common).expect("api common");

	fs::write(
		Common.join("extHost.protocol.ts"),
		Fixture("extHost.protocol.ts"),
	)
	.expect("protocol");

	fs::write(Common.join("extHost.helper.ts"), Fixture("extHost.helper.ts"))
		.expect("helper");

	fs::write(
		Common.join("extHost.api.impl.ts"),
		Fixture("extHost.api.impl.ts"),
	)
	.expect("api impl");

	let Actions = Editor.join("src/vs/workbench/browser/actions");

	fs::create_dir_all(&Actions).expect("workbench actions");

	fs::write(
		Actions.join("workspaceCommands.ts"),
		Fixture("workspaceCommands.ts"),
	)
	.expect("workbench commands");

	Editor
}

fn Write_Events(Out:&Path, Text:&str) {
	let Harness = Out.join("Harness");

	fs::create_dir_all(&Harness).expect("harness dir");

	fs::write(Harness.join("Events.json"), Text).expect("events");
}

fn Surface<'a>(Value:&'a Value, Name:&str) -> &'a Value {
	Value["surfaces"]
		.as_array()
		.expect("surfaces array")
		.iter()
		.find(|Row| Row["Surface"].as_str() == Some(Name))
		.unwrap_or_else(|| panic!("surface missing: {}", Name))
}

#[test]
fn WrapperChainAtoBtoHostIsInteractiveMock() {
	let Root = tempfile::tempdir().expect("temp root");

	let Editor = Editor(Root.path());

	let Out = Root.path().join("Out");

	::Policy::Parse_Count::Reset();

	::Schema::Parse_Count::Reset();

	let Value = ::Policy::Policy::Fn(&Editor, &Out).expect("policy");

	eprintln!(
		"TEMP_PARSES policy_fixture policy={} schema={} total={}",
		::Policy::Parse_Count::Get(),
		::Schema::Parse_Count::Get(),
		::Policy::Parse_Count::Get() + ::Schema::Parse_Count::Get()
	);

	let Row = Surface(&Value, "VSCodeAPI/workspace/pick");

	assert_eq!(Row["Effect"].as_str(), Some("Interactive"));

	assert_eq!(Row["Strategy"].as_str(), Some("Mock"));

	assert_eq!(Row["Channel"].as_str(), Some("MainThreadQuickOpen"));

	assert_eq!(Row["Skip"].as_bool(), Some(false));

	let Witness:Vec<&str> = Row["Witness"]
		.as_array()
		.expect("witness")
		.iter()
		.filter_map(Value::as_str)
		.collect();

	assert_eq!(Witness.len(), 4, "surface -> A -> B -> host: {:?}", Witness);

	assert_eq!(Witness[0], "VSCodeAPI/workspace/pick");

	assert!(Witness[1].ends_with("#A"), "witness[1] = {}", Witness[1]);

	assert!(Witness[2].ends_with("#B"), "witness[2] = {}", Witness[2]);

	assert_eq!(Witness[3], "ExtHostRPC/MainThreadQuickOpen/$showQuickPick");
}

#[test]
fn CommandHandlerToPickerChannelIsInteractiveMock() {
	let Root = tempfile::tempdir().expect("temp root");

	let Editor = Editor(Root.path());

	let Out = Root.path().join("Out");

	let Value = ::Policy::Policy::Fn(&Editor, &Out).expect("policy");

	for (Surface_Name, Command_Id) in [
		("VSCodeAPI/workspace/pickFolder", "_workbench.pickFixtureFolder"),
		(
			"VSCodeAPI/workspace/pickChainedFolder",
			"_workbench.pickFixtureChainedFolder",
		),
	] {
		let Row = Surface(&Value, Surface_Name);

		assert_eq!(Row["Effect"].as_str(), Some("Interactive"));

		assert_eq!(Row["Strategy"].as_str(), Some("Mock"));

		assert_eq!(Row["Channel"].as_str(), Some("WorkbenchQuickInput"));

		let Witness:Vec<&str> = Row["Witness"]
			.as_array()
			.expect("witness")
			.iter()
			.filter_map(Value::as_str)
			.collect();

		assert_eq!(
			Witness.len(),
			5,
			"surface -> helper -> command -> handler -> channel: {:?}",
			Witness
		);

		assert_eq!(Witness[0], Surface_Name);

		assert!(
			Witness[1].ends_with("#PickFolder")
				|| Witness[1].ends_with("#PickChainedFolder")
		);

		assert_eq!(Witness[2], format!("Command:{}", Command_Id));

		assert!(Witness[3].ends_with(&format!("#Command:{}", Command_Id)));

		assert_eq!(Witness[4], "Workbench/WorkbenchQuickInput/pick");

		let Evidence:Vec<&str> = Row["Evidence"]
			.as_array()
			.expect("evidence")
			.iter()
			.filter_map(Value::as_str)
			.collect();

		assert!(
			Evidence.iter().any(|Line| {
				Line.contains(&format!(
					"Command:{} -> {}#Command:{} -> \
					 Workbench/WorkbenchQuickInput/pick",
					Command_Id,
					"src/vs/workbench/browser/actions/workspaceCommands.ts",
					Command_Id
				))
			}),
			"evidence must record command -> handler -> channel: {:?}",
			Evidence
		);
	}

	let Missing = Surface(&Value, "VSCodeAPI/workspace/pickMissing");

	assert_eq!(Missing["Effect"].as_str(), Some("Pure"));

	let Unresolved:Vec<&str> = Missing["Unresolved"]
		.as_array()
		.expect("unresolved")
		.iter()
		.filter_map(Value::as_str)
		.collect();

	assert!(
		Unresolved.iter().any(|Fact| {
			Fact.contains("Command_Missing: _workbench.notRegistered")
		}),
		"unregistered command must stay unresolved: {:?}",
		Unresolved
	);
}

#[test]
fn PureSurfaceWithoutObservedEvidence() {
	let Root = tempfile::tempdir().expect("temp root");

	let Editor = Editor(Root.path());

	let Out = Root.path().join("Out");

	let Value = ::Policy::Policy::Fn(&Editor, &Out).expect("policy");

	let Row = Surface(&Value, "VSCodeAPI/workspace/observed");

	assert_eq!(Row["Effect"].as_str(), Some("Pure"));

	assert_eq!(Row["Strategy"].as_str(), Some("Fuzz"));

	assert_eq!(Row["Skip"].as_bool(), Some(false));

	assert_eq!(Value["observed"]["present"].as_bool(), Some(false));
}

#[test]
fn ObservedStackEdgeChangesClassification() {
	let Root = tempfile::tempdir().expect("temp root");

	let Editor = Editor(Root.path());

	let Out = Root.path().join("Out");

	Write_Events(
		&Out,
		r#"{"events":[{"Port":"ExtHostRPC/MainThreadBulkEdits/$tryApplyWorkspaceEdit","Stack":["VSCodeAPI/workspace/observed","ExtHostRPC/MainThreadBulkEdits/$tryApplyWorkspaceEdit"]}]}"#,
	);

	let Value = ::Policy::Policy::Fn(&Editor, &Out).expect("policy");

	let Row = Surface(&Value, "VSCodeAPI/workspace/observed");

	assert_eq!(Row["Effect"].as_str(), Some("Mutating"));

	assert_eq!(Row["Strategy"].as_str(), Some("Sandbox"));

	assert_eq!(Row["Channel"].as_str(), Some("MainThreadBulkEdits"));

	assert_eq!(Row["Skip"].as_bool(), Some(false));

	assert_eq!(Value["observed"]["present"].as_bool(), Some(true));

	assert_eq!(Value["observed"]["events"].as_u64(), Some(1));

	assert!(
		Value["observed"]["edges"].as_u64().unwrap_or(0) >= 1,
		"observed edges: {}",
		Value["observed"]
	);
}

#[test]
fn ObservedPermutationInvariance() {
	let Root = tempfile::tempdir().expect("temp root");

	let Editor = Editor(Root.path());

	let Event_Pick = r#"{"Port":"VSCodeAPI/workspace/pick","Stack":["VSCodeAPI/workspace/pick","ExtHostRPC/MainThreadQuickOpen/$showQuickPick"]}"#;

	let Event_Observed = r#"{"Port":"ExtHostRPC/MainThreadBulkEdits/$tryApplyWorkspaceEdit","Stack":["VSCodeAPI/workspace/observed","ExtHostRPC/MainThreadBulkEdits/$tryApplyWorkspaceEdit"]}"#;

	let First = Root.path().join("First");

	Write_Events(
		&First,
		&format!(r#"{{"events":[{},{}]}}"#, Event_Pick, Event_Observed),
	);

	let Second = Root.path().join("Second");

	Write_Events(
		&Second,
		&format!(r#"{{"events":[{},{}]}}"#, Event_Observed, Event_Pick),
	);

	let First_Value =
		::Policy::Policy::Fn(&Editor, &First).expect("first policy");

	let Second_Value =
		::Policy::Policy::Fn(&Editor, &Second).expect("second policy");

	assert_eq!(
		First_Value["surfaces"], Second_Value["surfaces"],
		"surface classifications must be permutation invariant"
	);

	assert_eq!(
		First_Value["counts"], Second_Value["counts"],
		"counts must be permutation invariant"
	);

	let First_Row = Surface(&First_Value, "VSCodeAPI/workspace/observed");

	assert_eq!(First_Row["Effect"].as_str(), Some("Mutating"));

	let Second_Row = Surface(&Second_Value, "VSCodeAPI/workspace/observed");

	assert_eq!(Second_Row["Effect"].as_str(), Some("Mutating"));
}

#[test]
fn RefusesMalformedEvents() {
	let Root = tempfile::tempdir().expect("temp root");

	let Editor = Editor(Root.path());

	let Invalid_JSON = Root.path().join("InvalidJson");

	Write_Events(&Invalid_JSON, "{ not json");

	let Error = ::Policy::Policy::Fn(&Editor, &Invalid_JSON)
		.expect_err("invalid JSON must refuse");

	assert!(Error.contains("Events_Invalid"), "unexpected refusal: {}", Error);

	let Invalid_Row = Root.path().join("InvalidRow");

	Write_Events(&Invalid_Row, r#"{"events":[1]}"#);

	let Error = ::Policy::Policy::Fn(&Editor, &Invalid_Row)
		.expect_err("non-object event row must refuse");

	assert!(
		Error.contains("Events_Invalid") && Error.contains("not an object"),
		"unexpected refusal: {}",
		Error
	);

	let Invalid_Stack = Root.path().join("InvalidStack");

	Write_Events(
		&Invalid_Stack,
		r#"{"events":[{"Port":"VSCodeAPI/workspace/pick","Stack":"bad"}]}"#,
	);

	let Error = ::Policy::Policy::Fn(&Editor, &Invalid_Stack)
		.expect_err("non-array Stack must refuse");

	assert!(
		Error.contains("Events_Invalid")
			&& Error.contains("Stack is not an array"),
		"unexpected refusal: {}",
		Error
	);
}

/// Adds fixture test files under a synthetic Editor test tree.
fn Editor_With_Tests(Root:&Path) -> PathBuf {
	let Editor = Editor(Root);

	let Tests = Editor.join("src/vs/workbench/api/test");

	fs::create_dir_all(&Tests).expect("api test dir");

	fs::write(Tests.join("a.ts"), Fixture("TestCorroborate.ts"))
		.expect("interactive test fixture");

	fs::write(Tests.join("b.ts"), Fixture("TestCorroborateNoInteractive.ts"))
		.expect("non-interactive test fixture");

	Editor
}

/// Proves corroboration keeps interactive, skip and mock rows with spans in
/// interactive files and drops mock rows from files without interactive APIs.
#[test]
fn Corroborate_Collects_Sorted_Spanned_Evidence() {
	let Root = tempfile::tempdir().expect("temp root");

	let Editor = Editor_With_Tests(Root.path());

	let Rows = ::Policy::Corroborate::Fn(&Editor).expect("corroboration");

	assert!(!Rows.is_empty());

	let Kinds:Vec<&str> = Rows.iter().map(|Row| Row.Kind.as_str()).collect();

	assert!(Kinds.contains(&"Interactive"));

	assert!(Kinds.contains(&"Skip"));

	assert!(Kinds.contains(&"Mock"));

	assert!(Rows.iter().any(|Row| {
		Row.File == "src/vs/workbench/api/test/a.ts"
			&& Row.Kind == "Interactive"
			&& Row.Name == "showQuickPick"
	}));

	assert!(Rows.iter().any(|Row| {
		Row.File == "src/vs/workbench/api/test/a.ts"
			&& Row.Kind == "Skip"
			&& Row.Name == "skip"
	}));

	assert!(Rows.iter().any(|Row| {
		Row.File == "src/vs/workbench/api/test/a.ts"
			&& Row.Kind == "Mock"
			&& Row.Name == "MainThreadQuickOpenShape"
	}));

	// The second file has no interactive reference, so only its skip row
	// survives.
	let Second:Vec<&::Policy::Corroborate::Evidence> = Rows
		.iter()
		.filter(|Row| Row.File == "src/vs/workbench/api/test/b.ts")
		.collect();

	assert_eq!(Second.len(), 1);

	assert_eq!(Second[0].Kind, "Skip");

	assert_eq!(Second[0].Name, "skip");

	for Row in &Rows {
		assert!(Row.Line >= 1 && Row.Column >= 1, "{Row:?}");

		assert!(Row.Start < Row.End, "{Row:?}");

		assert!(!Row.Text.is_empty(), "{Row:?}");

		assert!(!Row.Text.contains('\n'), "{Row:?}");
	}

	for Pair in Rows.windows(2) {
		let Left = (&Pair[0].File, Pair[0].Start, &Pair[0].Kind, &Pair[0].Name);

		let Right =
			(&Pair[1].File, Pair[1].Start, &Pair[1].Kind, &Pair[1].Name);

		assert!(Left < Right, "rows not sorted/deduped: {Left:?} >= {Right:?}");
	}
}

/// Proves `Policy.json` carries the corroboration rows with camelCase keys.
#[test]
fn Policy_Writes_Corroboration_Evidence() {
	let Root = tempfile::tempdir().expect("temp root");

	let Editor = Editor_With_Tests(Root.path());

	let Out = Root.path().join("Out");

	let Value = ::Policy::Policy::Fn(&Editor, &Out).expect("policy");

	let Corroboration =
		Value["corroboration"].as_array().expect("corroboration array");

	let Rows = ::Policy::Corroborate::Fn(&Editor).expect("corroboration");

	assert_eq!(Corroboration.len(), Rows.len());

	for Row in Corroboration {
		for Key in
			["file", "line", "column", "start", "end", "kind", "name", "text"]
		{
			assert!(
				Row.get(Key).is_some(),
				"missing corroboration key {Key} in {Row}"
			);
		}

		assert!(Row["line"].as_u64().unwrap_or(0) >= 1);

		assert!(Row["kind"].as_str().is_some_and(|Kind| {
			Kind == "Interactive" || Kind == "Skip" || Kind == "Mock"
		}));
	}

	let Written = Hosted::JSON::Read(&Out.join("Policy.json"))
		.expect("Policy.json valid");

	assert_eq!(Written["corroboration"], Value["corroboration"]);
}
