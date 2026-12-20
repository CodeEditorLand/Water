//! Policy tests: real Editor counts, exact classifications, determinism,
//! refusals.

use std::path::{Path, PathBuf};

use serde_json::Value;

fn Editor() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../..")
		.join("Dependency/Microsoft/Dependency/Editor")
}

fn Surface<'a>(Value:&'a Value, Name:&str) -> &'a Value {

	Value["surfaces"]
		.as_array()
		.expect("surfaces array")
		.iter()
		.find(|Row| Row["Surface"].as_str() == Some(Name))
		.unwrap_or_else(|| panic!("surface missing: {}", Name))
}

fn Count(Map:&Value, Key:&str) -> u64 {

	Map.get(Key)
		.and_then(Value::as_u64)
		.unwrap_or_else(|| panic!("count missing: {} in {}", Key, Map))
}

/// Writes the seven route-declared Node builtins into `<Out>/Dictionary.json`.
fn Write_Dictionary(Out:&Path) {

	let Surfaces = [
		"Node/fs",

		"Node/os",

		"Node/crypto",

		"Node/child_process",

		"Node/net",

		"Node/http",

		"Node/worker_threads",
	];

	let Value = serde_json::json!({ "surfaces": Surfaces });

	std::fs::write(Out.join("Dictionary.json"), Value.to_string())
		.expect("write Dictionary.json");
}

#[test]
fn CountsMatchPolicy() {

	let Out = tempfile::tempdir().expect("temp out");

	Write_Dictionary(Out.path());

	let Value = ::Policy::Policy::Fn(&Editor(), Out.path()).expect("policy");

	let Surfaces = Value["surfaces"].as_array().expect("surfaces array");

	assert_eq!(Surfaces.len(), 550, "total surfaces");

	let Counts = &Value["counts"];

	assert_eq!(Count(Counts, "total"), 550);

	assert_eq!(Count(Counts, "skip"), 1);

	let Effects = &Counts["effects"];

	assert_eq!(Count(Effects, "pure"), 220);

	assert_eq!(Count(Effects, "read"), 318);

	assert_eq!(Count(Effects, "mutating"), 2);

	assert_eq!(Count(Effects, "notify"), 4);

	assert_eq!(Count(Effects, "interactive"), 5);

	assert_eq!(Count(Effects, "external"), 1);

	let Strategies = &Counts["strategies"];

	assert_eq!(Count(Strategies, "fuzz"), 542);

	assert_eq!(Count(Strategies, "sandbox"), 2);

	assert_eq!(Count(Strategies, "mock"), 5);

	assert_eq!(Count(Strategies, "skip"), 1);
}

#[test]
fn RouteRowsCoverShapesAndDictionaryNodes() {

	let Out = tempfile::tempdir().expect("temp out");

	Write_Dictionary(Out.path());

	let Value = ::Policy::Policy::Fn(&Editor(), Out.path()).expect("policy");

	let Surfaces = Value["surfaces"].as_array().expect("surfaces array");

	let Names:Vec<&str> =
		Surfaces.iter().filter_map(|Row| Row["Surface"].as_str()).collect();

	assert!(Names.windows(2).all(|Pair| Pair[0] < Pair[1]));

	let Shape = Surface(&Value, "ExtHostRPC/ExtHostAuthenticationShape");

	assert_eq!(Shape["Effect"].as_str(), Some("Read"));

	assert_eq!(Shape["Strategy"].as_str(), Some("Fuzz"));

	assert_eq!(Shape["Skip"].as_bool(), Some(false));

	assert_eq!(
		Shape["Witness"],

		serde_json::json!(["ExtHostRPC/ExtHostAuthenticationShape"])
	);

	let Node = Surface(&Value, "Node/fs");

	assert_eq!(Node["Effect"].as_str(), Some("Read"));

	assert_eq!(Node["Strategy"].as_str(), Some("Fuzz"));

	assert_eq!(Node["Skip"].as_bool(), Some(false));

	assert_eq!(Node["Witness"], serde_json::json!(["Node/fs"]));

	assert!(
		!Shape["Reason"].as_str().unwrap_or("").is_empty(),

		"route row reason must be non-empty"
	);

	assert!(
		!Node["Reason"].as_str().unwrap_or("").is_empty(),

		"node row reason must be non-empty"
	);
}

#[test]
fn MissingDictionaryKeepsShapeRows() {

	let Out = tempfile::tempdir().expect("temp out");

	let Value = ::Policy::Policy::Fn(&Editor(), Out.path()).expect("policy");

	let Surfaces = Value["surfaces"].as_array().expect("surfaces array");

	assert_eq!(Surfaces.len(), 543, "370 surfaces + 173 shapes");

	assert!(Surfaces.iter().any(|Row| {
		Row["Surface"]
			.as_str()
			.is_some_and(|Name| Name.starts_with("ExtHostRPC/"))
	}));

	assert!(!Surfaces.iter().any(|Row| {
		Row["Surface"].as_str().is_some_and(|Name| Name.starts_with("Node/"))
	}));
}

#[test]
fn RefusesMalformedDictionary() {

	let Out = tempfile::tempdir().expect("temp out");

	std::fs::write(Out.path().join("Dictionary.json"), "{ not json")
		.expect("write malformed Dictionary.json");

	let Error = ::Policy::Policy::Fn(&Editor(), Out.path())
		.expect_err("malformed Dictionary.json must refuse");

	assert!(
		Error.contains("Dictionary_Invalid")
			&& Error.contains("Dictionary.json"),

		"unexpected refusal: {}",

		Error
	);
}

#[test]
fn ExactClassifications() {

	let Out = tempfile::tempdir().expect("temp out");

	let Value = ::Policy::Policy::Fn(&Editor(), Out.path()).expect("policy");

	struct Expected {
		Surface:&'static str,

		Effect:&'static str,

		Strategy:&'static str,

		Channel:&'static str,

		Skip:bool,
	}

	let Cases = [
		Expected {
			Surface:"VSCodeAPI/window/showInformationMessage",

			Effect:"Notify",

			Strategy:"Fuzz",

			Channel:"MainThreadMessageService",

			Skip:false,
		},

		Expected {
			Surface:"VSCodeAPI/window/showInputBox",

			Effect:"Interactive",

			Strategy:"Mock",

			Channel:"MainThreadQuickOpen",

			Skip:false,
		},

		Expected {
			Surface:"VSCodeAPI/window/showQuickPick",

			Effect:"Interactive",

			Strategy:"Mock",

			Channel:"MainThreadQuickOpen",

			Skip:false,
		},

		Expected {
			Surface:"VSCodeAPI/window/showOpenDialog",

			Effect:"Interactive",

			Strategy:"Mock",

			Channel:"MainThreadDiaglogs",

			Skip:false,
		},

		Expected {
			Surface:"VSCodeAPI/window/showSaveDialog",

			Effect:"Interactive",

			Strategy:"Mock",

			Channel:"MainThreadDiaglogs",

			Skip:false,
		},

		Expected {
			Surface:"VSCodeAPI/workspace/applyEdit",

			Effect:"Mutating",

			Strategy:"Sandbox",

			Channel:"MainThreadBulkEdits",

			Skip:false,
		},

		Expected {
			Surface:"VSCodeAPI/env/openExternal",

			Effect:"External",

			Strategy:"Skip",

			Channel:"MainThreadWindow",

			Skip:true,
		},

		// The `_workbench.pickWorkspaceFolder` command resolves to its
		// workbench handler, which calls `IQuickInputService.pick`, so the
		// closure reaches the WorkbenchQuickInput picker channel.
		Expected {
			Surface:"VSCodeAPI/window/showWorkspaceFolderPick",

			Effect:"Interactive",

			Strategy:"Mock",

			Channel:"WorkbenchQuickInput",

			Skip:false,
		},
	];

	for Case in Cases {
		let Row = Surface(&Value, Case.Surface);

		assert_eq!(
			Row["Effect"].as_str(),

			Some(Case.Effect),

			"effect of {}",

			Case.Surface
		);

		assert_eq!(
			Row["Strategy"].as_str(),

			Some(Case.Strategy),

			"strategy of {}",

			Case.Surface
		);

		assert_eq!(
			Row["Channel"].as_str(),

			Some(Case.Channel),

			"channel of {}",

			Case.Surface
		);

		assert_eq!(
			Row["Skip"].as_bool(),

			Some(Case.Skip),

			"skip of {}",

			Case.Surface
		);
	}
}

#[test]
fn DeterminismByteIdentical() {

	let First = tempfile::tempdir().expect("first out");

	let Second = tempfile::tempdir().expect("second out");

	::Policy::Policy::Fn(&Editor(), First.path()).expect("first policy");

	::Policy::Policy::Fn(&Editor(), Second.path()).expect("second policy");

	let First_Bytes = std::fs::read(First.path().join("Policy.json"))
		.expect("first Policy.json");

	let Second_Bytes = std::fs::read(Second.path().join("Policy.json"))
		.expect("second Policy.json");

	assert_eq!(First_Bytes, Second_Bytes, "two runs must be byte-identical");
}

#[test]
fn CorroborationEvidenceFromEditorTests() {

	let Out = tempfile::tempdir().expect("temp out");

	let Value = ::Policy::Policy::Fn(&Editor(), Out.path()).expect("policy");

	let Rows = Value["corroboration"].as_array().expect("corroboration array");

	assert!(!Rows.is_empty(), "expected VS Code test evidence");

	assert!(Rows.iter().any(|Row| Row["kind"] == "Interactive"));

	assert!(Rows.iter().any(|Row| Row["kind"] == "Skip"));

	for Row in Rows {
		let File = Row["file"].as_str().expect("file");

		assert!(
			File.starts_with("src/vs/workbench/api/test/"),

			"unexpected file {File}"
		);

		assert!(Row["line"].as_u64().unwrap_or(0) >= 1);

		assert!(Row["column"].as_u64().unwrap_or(0) >= 1);

		assert!(Row["start"].as_u64() < Row["end"].as_u64());
	}

	let Sample = Rows
		.iter()
		.find(|Row| Row["kind"] == "Interactive")
		.expect("interactive sample");

	let File = Sample["file"].as_str().expect("sample file");

	let Source = std::fs::read_to_string(Editor().join(File)).expect("source");

	let Start = Sample["start"].as_u64().expect("start") as usize;

	let End = Sample["end"].as_u64().expect("end") as usize;

	let Slice = Source
		.get(Start..End)
		.expect("span within source")
		.split_whitespace()
		.collect::<Vec<_>>()
		.join(" ");

	assert_eq!(Slice, Sample["text"].as_str().expect("text"));
}

#[test]
fn RefusesMissingEditor() {

	let Out = tempfile::tempdir().expect("temp out");

	let Missing = Out.path().join("NoSuchEditor");

	let Error = ::Policy::Policy::Fn(&Missing, Out.path())
		.expect_err("missing Editor must refuse");

	assert!(Error.contains("Editor_Missing"), "unexpected refusal: {}", Error);
}

#[test]
fn RefusesMissingSource() {

	let Root = tempfile::tempdir().expect("temp root");

	let Editor = Root.path().join("Editor");

	let Common = Editor.join("src/vs/workbench/api/common");

	std::fs::create_dir_all(&Common).expect("api common dir");

	std::fs::write(Common.join("extHost.api.impl.ts"), "export {};\n")
		.expect("api impl");

	let Out = Root.path().join("Out");

	let Error = ::Policy::Policy::Fn(&Editor, &Out)
		.expect_err("missing protocol source must refuse");

	assert!(
		Error.contains("Source_Missing")
			&& Error.contains("extHost.protocol.ts"),

		"unexpected refusal: {}",

		Error
	);

	let _ = Path::new(&Error);
}
