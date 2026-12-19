//! # Water::Test::Assembly: Element assembly tests
//!
//! ## What this is
//!
//! Tests for the Water Element: weave legality, strand enumeration, seep hop
//! rules, tile state transitions, layer chain ordering, the repository merge
//! rule, and the full Example loop pass.
//!
//! ## What it refuses
//!
//! - Any rule that does not hold: the test fails.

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

use std::{collections::BTreeMap, path::PathBuf};

use Water::{
	Code,
	Example,
	Fabric,
	File,
	JSON,
	Layer,
	LayerKind,
	Port,
	Promoter,
	Repository,
	Role,
	Seep,
	Splash,
	State,
	Tile,
	Token,
	VSCode,
	Wafer,
	Walk,
	Weave,
	Wire,
};

use Spatial::Path as SharedPath;

fn Mini() -> Fabric::Struct {
	let Port = vec![
		Port::Struct {
			ID:"A/Surface".into(),
			Role:Role::Enum::Surface,
			Transports:vec!["RPCProtocol".into()],
			Techs:vec!["JS".into()],
			In:vec![],
			Out:vec![],
		},
		Port::Struct {
			ID:"B/Boundary".into(),
			Role:Role::Enum::Boundary,
			Transports:vec!["RPCProtocol".into()],
			Techs:vec!["Node".into()],
			In:vec![],
			Out:vec![],
		},
		Port::Struct {
			ID:"C/Surface".into(),
			Role:Role::Enum::Surface,
			Transports:vec!["RPCProtocol".into()],
			Techs:vec!["Node".into()],
			In:vec![],
			Out:vec![],
		},
		Port::Struct {
			ID:"D/Capability".into(),
			Role:Role::Enum::Capability,
			Transports:vec!["RPCProtocol".into(), "InProcess".into()],
			Techs:vec!["OS".into()],
			In:vec![],
			Out:vec![],
		},
	];

	let Wire = vec![
		Wire::Struct {
			From:"A/Surface".into(),

			To:"B/Boundary".into(),

			Transports:vec!["RPCProtocol".into()],

			Atoms:vec![],

			Cost:1,
		},
		Wire::Struct {
			From:"B/Boundary".into(),

			To:"C/Surface".into(),

			Transports:vec!["RPCProtocol".into()],

			Atoms:vec![],

			Cost:1,
		},
	];

	Fabric::Struct { Port, Weave:Vec::new(), Wire }
}

#[test]
fn Weave_Enumeration_Accepts_Legal_And_Refuses_Unknown_Tech() {
	let Fabric = Mini();

	let mut Selection = BTreeMap::new();

	Selection.insert("A/Surface".into(), "JS".into());

	Selection.insert("B/Boundary".into(), "Node".into());

	Selection.insert("C/Surface".into(), "Node".into());

	Selection.insert("D/Capability".into(), "OS".into());

	assert!(Fabric::Enumerate::Fn(&Fabric, "R3", &Selection).is_ok());

	Selection.insert("A/Surface".into(), "Rust".into());

	assert_eq!(
		Fabric::Enumerate::Fn(&Fabric, "R3", &Selection).unwrap_err(),
		"Weave_Unknown_Tech:A/Surface:Rust"
	);
}

#[test]
fn Strand_Enumerates_Paths() {
	let Strands = Fabric::Strand::Fn(&Mini(), "A/Surface", "C/Surface", 8);

	assert_eq!(Strands.len(), 1);

	assert_eq!(Strands[0], vec!["A/Surface", "B/Boundary", "C/Surface"]);
}

#[test]
fn Seep_Refuses_Surface_To_Capability() {
	let Fabric = Mini();

	assert_eq!(
		Seep::Check::Fn(
			&Fabric,
			"A/Surface",
			"D/Capability",
			"InProcess",
			&["Pass"],
			"flow-1",
			0
		)
		.unwrap_err(),
		"Transport_Unavailable"
	);

	assert_eq!(
		Seep::Check::Fn(
			&Fabric,
			"A/Surface",
			"D/Capability",
			"RPCProtocol",
			&["Pass"],
			"flow-1",
			0,
		)
		.unwrap_err(),
		"Capability_Needs_Host"
	);
}

#[test]
fn Seep_Accepts_Surface_To_Boundary() {
	let Row = Seep::Check::Fn(
		&Mini(),
		"A/Surface",
		"B/Boundary",
		"RPCProtocol",
		&["Encode", "Trace"],
		"flow-1",
		0,
	)
	.unwrap();

	assert_eq!(Row.Direction, "request");

	assert_eq!(Row.Digest.len(), 64);
}

#[test]
fn Wafer_Transitions_Follow_State_Machine() {
	let Tile = Wafer::Struct::New("R3", "A/Surface");

	assert_eq!(Tile.State, State::Enum::Unbound);

	let Active = Wafer::Transition::Fn(
		&Wafer::Transition::Fn(
			&Wafer::Transition::Fn(&Tile, "Observe", "loop").unwrap(),
			"Bind",
			"loop",
		)
		.unwrap(),
		"Activate",
		"loop",
	)
	.unwrap();

	assert_eq!(Active.State, State::Enum::Active);

	assert!(Wafer::Transition::Fn(&Active, "Bind", "loop").is_err());

	let Archived = Wafer::Transition::Fn(
		&Wafer::Transition::Fn(&Active, "Retire", "loop").unwrap(),
		"Archive",
		"loop",
	)
	.unwrap();

	assert_eq!(Archived.State, State::Enum::Archived);
}

#[test]
fn Layer_Chain_Orders_And_Refuses_Collision() {
	let Layer = vec![
		Layer::Struct {
			ID:"T#10/Guard".into(),

			Tile:"T".into(),

			Kind:LayerKind::Enum::Guard,

			Handler:"guard".into(),

			Precedence:10,

			When:"args.force != true".into(),

			State:"Active".into(),

			Why:"test".into(),

			Digest:String::new(),
		},
		Layer::Struct {
			ID:"T#5/Middleware".into(),

			Tile:"T".into(),

			Kind:LayerKind::Enum::Middleware,

			Handler:"trace".into(),

			Precedence:5,

			When:String::new(),

			State:"Active".into(),

			Why:"test".into(),

			Digest:String::new(),
		},
	];

	let Trace = Layer::Chain::Trace(&Layer).unwrap();

	assert_eq!(Trace.first().unwrap(), "enter:5:Middleware:trace");

	assert_eq!(Trace.last().unwrap(), "exit:5:Middleware:trace");

	assert_eq!(
		Layer::Chain::Fn(&vec![Layer[0].clone(), Layer[0].clone()])
			.unwrap_err(),
		"Precedence_Collision"
	);
}

#[test]
fn Repository_Merge_Is_Idempotent_And_Refuses_Conflict() {
	let First = Repository::Merge::Fn(None, "row-a").unwrap();

	let Same = Repository::Merge::Fn(Some("row-a"), "row-a").unwrap();

	let Conflict = Repository::Merge::Fn(Some("row-a"), "row-b");

	assert!(First);

	assert!(!Same);

	assert_eq!(Conflict.unwrap_err(), "Digest_Conflict");
}

#[test]
fn Example_Runs_Full_Loop() {
	let Root =
		std::env::temp_dir().join(format!("WaterTest-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let Report = Example::Fn(&Root).unwrap();

	assert_eq!(Report.Tile, 4);

	assert_eq!(Report.Active, 1);

	assert_eq!(Report.Clone, 1);

	assert_eq!(Report.Gap, 3);

	assert_eq!(Report.Profile, 3);

	assert_eq!(Report.Events, 5);

	assert_eq!(Report.Receipt, 1);

	assert_eq!(Report.Layer, 2);

	assert_eq!(Report.Digest.len(), 64);

	let TileFile = Repository::Path::Fn(&Root, "R3", "Node/fs/readFileSync");

	let CloneFile = Repository::Path::Clone(
		&Root,
		"R3",
		"VSCodeAPI/workspace/openTextDocument",
		1,
	);

	assert!(TileFile.exists());

	assert!(CloneFile.exists());

	assert!(
		Repository::Read::Fn(
			&Repository::Struct::New(&Root),
			"R3",
			"Node/fs/readFileSync"
		)
		.is_some()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn VSCode_Parse_Builds_Fabric_From_Fixture() {
	let Root = std::env::temp_dir()
		.join(format!("WaterFixture-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("src/vscode-dts")).unwrap();

	std::fs::create_dir_all(Root.join("src/vs/workbench/api/common")).unwrap();

	std::fs::create_dir_all(Root.join("extensions/a")).unwrap();

	std::fs::create_dir_all(Root.join("src/vs/workbench/contrib/foo")).unwrap();

	std::fs::create_dir_all(Root.join("src/vs/editor/contrib/bar")).unwrap();

	std::fs::create_dir_all(Root.join("src/vs/platform/baz")).unwrap();

	std::fs::write(
		Root.join("src/vscode-dts/vscode.d.ts"),
		"declare module 'vscode' {\n	export namespace workspace {\n		export \
		 function openTextDocument(uri: Uri): Thenable<TextDocument>;\n	}\n}\n",
	)
	.unwrap();

	std::fs::write(
		Root.join("src/vs/workbench/api/common/extHost.protocol.ts"),
		"export interface MainThreadCommandsShape extends IDisposable {\n	\
		 $registerCommand(id: string): void;\n	$executeCommand(id: string): \
		 Promise<void>;\n}\nexport const MainContext = {\n	\
		 MainThreadCommands: \
		 createProxyIdentifier<MainThreadCommandsShape>('MainThreadCommands'),\
		 \n};\n",
	)
	.unwrap();

	std::fs::write(
		Root.join("extensions/a/package.json"),
		"{\"activationEvents\":[\"onCommand:x\"],\"contributes\":{\"commands\"\
		 :[{\"command\":\"x\",\"title\":\"X\"}],\"languages\":[{\"id\":\"a\"\
		 }],\"grammars\":[{\"language\":\"a\",\"scopeName\":\"source.a\",\"\
		 path\":\"a.json\"}]}}\n",
	)
	.unwrap();

	let Report = VSCode::Parse::Fn(&Root).unwrap();

	assert_eq!(Report.Namespaces, 1);

	assert_eq!(Report.Members, 1);

	assert_eq!(Report.Shapes, 1);

	assert_eq!(Report.DollarMethods, 2);

	assert_eq!(Report.RegisterMethods, 1);

	assert_eq!(Report.ProxyIdentifiers, 1);

	assert_eq!(Report.Manifests, 1);

	assert_eq!(Report.Commands, 1);

	assert_eq!(Report.Languages, 1);

	assert_eq!(Report.Grammars, 1);

	assert_eq!(Report.ActivationEvents, 1);

	assert_eq!(Report.WorkbenchContribs, 1);

	assert_eq!(Report.EditorContribs, 1);

	assert_eq!(Report.PlatformDirs, 1);

	assert_eq!(Report.Fabric.Weave.len(), 1);

	assert!(
		Report
			.Fabric
			.Port
			.iter()
			.any(|Item| Item.ID == "VSCodeAPI/workspace/openTextDocument")
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Clone_On_Reentry_Creates_Child_Wafer_And_Refuses_Over_Depth() {
	let Base = Wafer::Transition::Fn(
		&Wafer::Struct::New("R3", "Node/fs/readFileSync"),
		"Observe",
		"loop",
	)
	.unwrap();

	let Child = Wafer::Clone::Fn(&Base, 1, "flow-1", 8).unwrap();

	assert_eq!(Child.ID, "R3/Node/fs/readFileSync@1");

	assert_eq!(Child.Parent.as_deref(), Some("R3/Node/fs/readFileSync"));

	assert_eq!(Child.Depth, 1);

	assert_eq!(Child.Flow, "flow-1");

	assert_eq!(Child.State, State::Enum::Observed);

	assert_eq!(Child.Digest.len(), 64);

	assert_eq!(
		Wafer::Clone::Fn(&Base, 0, "flow-1", 8).unwrap_err(),
		"Depth_Exceeded"
	);

	assert_eq!(
		Wafer::Clone::Fn(&Base, 9, "flow-1", 8).unwrap_err(),
		"Depth_Exceeded"
	);
}

#[test]
fn Promoter_Classify_Matches_Prefix_And_Falls_Back_To_Semantic() {
	let Rules = Promoter::Load::Defaults();

	assert_eq!(
		Promoter::Classify::Fn(&Rules, "Node/fs/readFileSync").Class,
		"mechanical"
	);

	assert_eq!(
		Promoter::Classify::Fn(&Rules, "ExtHostRPC/MainThreadCommandsShape")
			.Class,
		"mechanical"
	);

	assert_eq!(
		Promoter::Classify::Fn(
			&Rules,
			"VSCodeAPI/window/showInformationMessage"
		)
		.Class,
		"mechanical"
	);

	assert_eq!(
		Promoter::Classify::Fn(&Rules, "VSCodeAPI/workspace/openTextDocument")
			.Class,
		"semantic"
	);
}

#[test]
fn Walk_Lists_Files_Entries_And_Directories() {
	let Root = std::env::temp_dir().join(format!("WaterWalk-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("A")).unwrap();
	std::fs::create_dir_all(Root.join("B")).unwrap();
	std::fs::write(Root.join("A").join("One.rs"), "fn A() {}\n").unwrap();
	std::fs::write(Root.join("A").join("Two.txt"), "text").unwrap();
	std::fs::write(Root.join("B").join("Three.rs"), "fn B() {}\n").unwrap();

	let Rust = Walk::Files(&Root, Some("rs"));

	assert_eq!(Rust.len(), 2);
	assert!(Rust.iter().all(|Item| Item.extension().and_then(|Each| Each.to_str()) == Some("rs")));
	assert_eq!(Rust, Walk::Files(&Root, Some("rs")));

	let All = Walk::Files(&Root, None);

	assert_eq!(All.len(), 3);

	assert_eq!(Walk::Entries(&Root).len(), 2);
	assert_eq!(Walk::Directories(&Root), 2);
	assert!(Walk::Entries(&Root.join("missing")).is_empty());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn JSON_Reads_Writes_And_Parses() {
	let Root = std::env::temp_dir().join(format!("WaterJson-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let File = Root.join("nested").join("value.json");

	JSON::Write(&File, &serde_json::json!({ "a": [1, 2], "name": "water" })).unwrap();

	let Value = JSON::Read(&File).unwrap();

	assert_eq!(Value.get("name").and_then(|Item| Item.as_str()), Some("water"));
	assert!(File::Read(&File).unwrap().contains('\n'));
	assert!(JSON::Read_Optional(&Root.join("missing.json")).is_none());
	assert_eq!(JSON::Parse("{\"a\":1}").unwrap().get("a").and_then(|Item| Item.as_u64()), Some(1));
	assert!(JSON::Parse("not json").is_err());

	let TextFile = Root.join("compact.json");

	JSON::Write_Text(&TextFile, &serde_json::json!({ "a": 1 })).unwrap();

	assert_eq!(File::Read(&TextFile).unwrap(), "{\"a\":1}");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Shared_Path_Normalises_Relates_And_Slugs() {
	let Root = std::path::Path::new("/tmp/water-root");

	let File = Root.join("Configuration").join("Source").join("Map.rs");

	assert_eq!(SharedPath::Relative(Root, &File).as_deref(), Some("Configuration/Source/Map.rs"));
	assert_eq!(SharedPath::Relative(SharedPath_Root(), &File), None);
	assert_eq!(SharedPath::Relative_Or(Root, &File), "Configuration/Source/Map.rs");
	assert_eq!(SharedPath::Slash("a\\b.rs"), "a/b.rs");
	assert_eq!(SharedPath::Strip_Suffix("a/b.rs", ".rs"), "a/b");
	assert_eq!(SharedPath::Slug("VSCodeAPI/workspace/openTextDocument", &['/', '.', '$']), "VSCodeAPI_workspace_openTextDocument");
}

fn SharedPath_Root() -> &'static std::path::Path { std::path::Path::new("/elsewhere") }

#[test]
fn Token_Splits_Matches_Plural_And_Keys() {
	assert_eq!(Token::Tokens("openTextDocument"), vec!["open", "text", "document"]);
	assert_eq!(Token::Tokens("VSCodeAPI"), vec!["v", "s", "code", "a", "p", "i"]);
	assert!(Token::Same("lens", "lens"));
	assert!(Token::Same("lens", "lenses"));
	assert!(Token::Same("ranges", "range"));
	assert!(!Token::Same("lens", "range"));
	assert_eq!(Token::Key("ProvideDefinition"), "definition");
	assert_eq!(Token::Key("PrepareCallHierarchy"), "callhierarchy");
}

#[test]
fn Code_Renders_Ident_And_Reads_Const() {
	let Ident = Code::Ident("Mountain_Node");

	assert_eq!(Ident.to_string(), "Mountain_Node");

	let Rendered = Code::Render(quote::quote! { pub const A:&str = "a"; }, "// header");

	assert_eq!(Rendered, "// header\npub const A : & str = \"a\" ;\n");

	assert_eq!(
		Code::Const("pub const TILE:&str = \"Mountain/A\";\n", "TILE").as_deref(),
		Some("Mountain/A")
	);
	assert_eq!(Code::Const("pub const N:usize = 1;\n", "N"), None);
}
