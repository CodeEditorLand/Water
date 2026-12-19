//! Fixture tests: synthetic Editor tree, wrapper chain, observed stack,
//! permutation invariance and malformed events refusal.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

const PROTOCOL: &str = r#"
export interface MainThreadQuickOpenShape {
	$showQuickPick(options: QuickPickOptions): Thenable<string | undefined>;
}

export interface MainThreadBulkEditsShape {
	$tryApplyWorkspaceEdit(edit: WorkspaceEdit): Thenable<boolean>;
}

export const MainContext = {
	MainThreadQuickOpen: createProxyIdentifier<MainThreadQuickOpenShape>('MainThreadQuickOpen'),
	MainThreadBulkEdits: createProxyIdentifier<MainThreadBulkEditsShape>('MainThreadBulkEdits'),
};
"#;

const HELPER: &str = r#"
export function A(): Thenable<string | undefined> {
	return B();
}

export function B(): Thenable<string | undefined> {
	const proxy = rpc.getProxy(MainContext.MainThreadQuickOpen);
	return proxy.$showQuickPick({});
}
"#;

const API_IMPL: &str = r#"
import { A } from './extHost.helper';

function localHelper(): number {
	return 1;
}

const workspace: typeof vscode.workspace = {
	pick: (): Thenable<string | undefined> => {
		return A();
	},
	observed: (): number => {
		return localHelper();
	},
	pure: (): number => {
		return 1;
	},
};
"#;

fn Editor(Root: &Path) -> PathBuf {
	let Editor = Root.join("Editor");
	let Common = Editor.join("src/vs/workbench/api/common");
	fs::create_dir_all(&Common).expect("api common");
	fs::write(Common.join("extHost.protocol.ts"), PROTOCOL).expect("protocol");
	fs::write(Common.join("extHost.helper.ts"), HELPER).expect("helper");
	fs::write(Common.join("extHost.api.impl.ts"), API_IMPL).expect("api impl");
	Editor
}

fn Write_Events(Out: &Path, Text: &str) {
	let Harness = Out.join("Harness");
	fs::create_dir_all(&Harness).expect("harness dir");
	fs::write(Harness.join("events.json"), Text).expect("events");
}

fn Surface<'a>(Value: &'a Value, Name: &str) -> &'a Value {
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

	let Value = WaterPolicy::Policy::Fn(&Editor, &Out).expect("policy");
	let Row = Surface(&Value, "VSCodeAPI/workspace/pick");

	assert_eq!(Row["Effect"].as_str(), Some("Interactive"));
	assert_eq!(Row["Strategy"].as_str(), Some("Mock"));
	assert_eq!(Row["Channel"].as_str(), Some("MainThreadQuickOpen"));
	assert_eq!(Row["Skip"].as_bool(), Some(false));

	let Witness: Vec<&str> = Row["Witness"]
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
fn PureSurfaceWithoutObservedEvidence() {
	let Root = tempfile::tempdir().expect("temp root");
	let Editor = Editor(Root.path());
	let Out = Root.path().join("Out");

	let Value = WaterPolicy::Policy::Fn(&Editor, &Out).expect("policy");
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

	let Value = WaterPolicy::Policy::Fn(&Editor, &Out).expect("policy");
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

	let First_Value = WaterPolicy::Policy::Fn(&Editor, &First).expect("first policy");
	let Second_Value = WaterPolicy::Policy::Fn(&Editor, &Second).expect("second policy");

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
	let Error = WaterPolicy::Policy::Fn(&Editor, &Invalid_JSON)
		.expect_err("invalid JSON must refuse");
	assert!(
		Error.contains("Events_Invalid"),
		"unexpected refusal: {}",
		Error
	);

	let Invalid_Row = Root.path().join("InvalidRow");
	Write_Events(&Invalid_Row, r#"{"events":[1]}"#);
	let Error = WaterPolicy::Policy::Fn(&Editor, &Invalid_Row)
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
	let Error = WaterPolicy::Policy::Fn(&Editor, &Invalid_Stack)
		.expect_err("non-array Stack must refuse");
	assert!(
		Error.contains("Events_Invalid") && Error.contains("Stack is not an array"),
		"unexpected refusal: {}",
		Error
	);
}
