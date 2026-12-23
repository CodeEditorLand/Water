//! # LibraryWater::Test::Assembly: Element assembly tests
//!
//! ## Contract
//!
//! - Proves the Water model rules: weave enumeration accepts a legal tech
//!   selection and refuses an unknown tech
//!   (`Weave_Unknown_Tech:<port>:<tech>`), strand enumeration returns the path,
//!   seep refuses surface-to-capability without transport or host
//!   (`Transport_Unavailable`, `Capability_Needs_Host`) and accepts
//!   surface-to-boundary, wafer transitions follow the state machine, layer
//!   chains order by precedence and refuse collisions (`Precedence_Collision`),
//!   and repository merge is idempotent and refuses conflicts
//!   (`Digest_Conflict`).
//! - Proves the higher-level flows: `Example::Fn` runs the full loop and writes
//!   tile/clone files, `VSCode::Parse::Fn` builds a fabric from a fixture tree
//!   (the OXC fallback path) and from Rest's declared fact tables when
//!   `vscode-dts.json`, `vscode-protocol.json` and `vscode-schema.json` are
//!   present (without any `vscode.d.ts` or `extHost.protocol.ts` source), wafer
//!   clone creates a child and refuses depth out of range (`Depth_Exceeded`),
//!   promoter classification matches prefixes and falls back to semantic, and
//!   shared path and token helpers normalise, relate, slug, split, compare and
//!   key.
//! - `MUST` fail when any rule does not hold (mechanism: `assert!` /
//!   `assert_eq!` panics).
//!
//! ## Limits
//!
//! - `Example_Runs_Full_Loop`, `VSCode_Parse_Builds_Fabric_From_Fixture` and
//!   `VSCode_Parse_Prefers_Rest_Fact_Tables` write under the system temp
//!   directory and remove it afterwards.
//! - The suite exercises no network or real Node/V8 target; targets are
//!   loopback or fixture trees only.
//!
//! Test harness: cohesive fixtures and cases whose split would disturb fixture
//! behaviour.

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

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use LibraryWater::{
	Example,
	Fabric,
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
	VSCode,
	Wafer,
	Weave,
	Wire,
};
use Lexical::Token;
use Spatial::Path as SharedPath;

/// A minimal fabric: four ports and two wires for the rule tests.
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

/// Asserts a legal tech selection enumerates and an unknown tech is refused.
#[test]
fn Weave_Enumeration_Accepts_Legal_And_Refuses_Unknown_Tech() {
	let Fabric = Mini();

	let mut Selection = BBTreeMap::new();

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

/// Asserts strand enumeration finds the single path through the boundary.
#[test]
fn Strand_Enumerates_Paths() {
	let Strands = Fabric::Strand::Fn(&Mini(), "A/Surface", "C/Surface", 8);

	assert_eq!(Strands.len(), 1);

	assert_eq!(Strands[0], vec!["A/Surface", "B/Boundary", "C/Surface"]);
}

/// Asserts surface-to-capability seep is refused without transport or host.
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

/// Asserts surface-to-boundary seep yields a request row with a 64-char
/// digest.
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

/// Asserts wafer transitions follow Unbound -> Observed -> Bound -> Active ->
/// Retired -> Archived and refuse an invalid `Bind`.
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

/// Asserts layer chains order by precedence and refuse a duplicate precedence.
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

/// Asserts repository merge is idempotent for an equal row and refuses a
/// conflicting digest.
#[test]
fn Repository_Merge_Is_Idempotent_And_Refuses_Conflict() {
	assert!(Repository::Merge::Fn(None, "row-a").unwrap());

	assert!(!Repository::Merge::Fn(Some("row-a"), "row-a").unwrap());

	assert_eq!(
		Repository::Merge::Fn(Some("row-a"), "row-b").unwrap_err(),
		"Digest_Conflict"
	);
}

/// Asserts the full Example loop reports expected counts and writes its tile
/// and clone files.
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

	assert!(Repository::Path::Fn(&Root, "R3", "Node/fs/readFileSync").exists());

	assert!(
		Repository::Path::Clone(
			&Root,
			"R3",
			"VSCodeAPI/workspace/openTextDocument",
			1,
		)
		.exists()
	);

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

/// Asserts `VSCode::Parse::Fn` counts the fixture namespaces, shapes,
/// manifests, contributions and fabric entries through the OXC fallback path
/// (no Rest fact tables exist above the fixture).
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

/// Asserts `VSCode::Parse::Fn` reads Rest's declared fact tables instead of
/// parsing any VS Code source when they are present.
#[test]
fn VSCode_Parse_Prefers_Rest_Fact_Tables() {
	let Root = std::env::temp_dir()
		.join(format!("WaterFactsFixture-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let Land = Root.join("Land");

	let Repo = Land
		.join("Dependency")
		.join("Microsoft")
		.join("Dependency")
		.join("Editor");

	let Facts =
		Land.join("Element").join("Rest").join("Generated").join("Fact");

	// No `src/` tree is created under `Repo`: the fallback path would refuse a
	// missing `vscode.d.ts`, so a successful parse proves the fact tables were
	// read instead of the sources.
	std::fs::create_dir_all(&Repo).unwrap();

	std::fs::create_dir_all(Repo.join("extensions/a")).unwrap();

	std::fs::create_dir_all(&Facts).unwrap();

	let Dts = ::Schema::Schema::Inventory::Dts {
		Namespaces:2,

		Declarations:3,

		Members:4,

		Surface:vec![
			("workspace".to_string(), "openTextDocument".to_string()),
			("env".to_string(), "appName".to_string()),
		],
	};

	std::fs::write(
		Facts.join("vscode-dts.json"),
		serde_json::to_string_pretty(&Dts).unwrap(),
	)
	.unwrap();

	let mut ShapeMethods:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	ShapeMethods.insert(
		"MainThreadCommandsShape".to_string(),
		vec!["$executeCommand".to_string()],
	);

	let Inventory = ::Schema::Schema::Inventory::Protocol {
		Shapes:2,

		Shape_Names:vec![
			"MainThreadCommandsShape".to_string(),
			"ExtHostWorkspaceShape".to_string(),
		],

		Shape_Methods:ShapeMethods,

		Shape_Signatures:BBTreeMap::new(),

		Dollar_Methods:5,

		Register_Methods:1,

		Proxy_Identifiers:2,

		Proxy_Order:vec!["MainThreadCommandsShape".to_string()],
	};

	let ProtocolTable = serde_json::json!({
		"inventory": Inventory,
		"protocol": ::Schema::Schema::Protocol::Protocol::default(),
		"proxies": [],
	});

	std::fs::write(
		Facts.join("vscode-protocol.json"),
		serde_json::to_string_pretty(&ProtocolTable).unwrap(),
	)
	.unwrap();

	let Model = ::Schema::Schema::Model {
		Interfaces:vec![],

		Methods:vec![::Schema::Schema::Method {
			Name:"registerHoverProvider".to_string(),

			Namespace:"languages".to_string(),

			Params:vec![
				::Schema::Schema::Method_Param {
					Name:"selector".to_string(),

					Type:"DocumentSelector".to_string(),

					Optional:false,

					Rest:false,
				},
				::Schema::Schema::Method_Param {
					Name:"provider".to_string(),

					Type:"HoverProvider".to_string(),

					Optional:false,

					Rest:false,
				},
			],

			Return:"Disposable".to_string(),

			Signature:"registerHoverProvider(selector: DocumentSelector, \
				provider: HoverProvider): Disposable"
				.to_string(),

			Target:vec![],
		}],

		API:vec![],

		Types:Default::default(),
	};

	std::fs::write(
		Facts.join("vscode-schema.json"),
		serde_json::to_string_pretty(&Model).unwrap(),
	)
	.unwrap();

	let Report = VSCode::Parse::Fn(&Repo).unwrap();

	assert_eq!(Report.Namespaces, 2);

	assert_eq!(Report.Declarations, 3);

	assert_eq!(Report.Members, 4);

	assert_eq!(Report.Shapes, 2);

	assert_eq!(Report.DollarMethods, 5);

	assert_eq!(Report.RegisterMethods, 1);

	assert_eq!(Report.ProxyIdentifiers, 2);

	assert_eq!(
		Report.Protocol.Shape_Names,
		vec![
			"MainThreadCommandsShape".to_string(),
			"ExtHostWorkspaceShape".to_string(),
		]
	);

	for ID in [
		"VSCodeAPI/workspace/openTextDocument",
		"VSCodeAPI/env/appName",
		"VSCodeAPI/languages/registerHoverProvider",
		"ExtHostRPC/MainThreadCommandsShape",
	] {
		assert!(
			Report.Fabric.Port.iter().any(|Item| Item.ID == ID),
			"missing port {ID}"
		);
	}

	assert_eq!(Report.Fabric.Weave.len(), 1);

	let _ = std::fs::remove_dir_all(&Root);
}

/// Asserts wafer clone creates a child with the parent link and refuses depth
/// zero or above the limit.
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

/// Asserts promoter classification matches prefix rules and falls back to
/// semantic for `openTextDocument`.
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

/// Asserts shared path helpers normalise, relate, strip suffixes and slug.
#[test]
fn Shared_Path_Normalises_Relates_And_Slugs() {
	let Root = std::path::Path::new("/tmp/water-root");

	let File = Root.join("Configuration").join("Source").join("Map.rs");

	assert_eq!(
		SharedPath::Relative(Root, &File).as_deref(),
		Some("Configuration/Source/Map.rs")
	);

	assert_eq!(SharedPath::Relative(SharedPath_Root(), &File), None);

	assert_eq!(
		SharedPath::Relative_Or(Root, &File),
		"Configuration/Source/Map.rs"
	);

	assert_eq!(SharedPath::Slash("a\\b.rs"), "a/b.rs");

	assert_eq!(SharedPath::Strip_Suffix("a/b.rs", ".rs"), "a/b");

	assert_eq!(
		SharedPath::Slug(
			"VSCodeAPI/workspace/openTextDocument",
			&['/', '.', '$']
		),
		"VSCodeAPI_workspace_openTextDocument"
	);
}

/// A root outside `/tmp/water-root` for the non-relative path assertion.
fn SharedPath_Root() -> &'static std::path::Path {
	std::path::Path::new("/elsewhere")
}

/// Asserts token splitting, plural-tolerant comparison and key extraction.
#[test]
fn Token_Splits_Matches_Plural_And_Keys() {
	assert_eq!(
		Token::Tokens("openTextDocument"),
		vec!["open", "text", "document"]
	);

	assert_eq!(
		Token::Tokens("VSCodeAPI"),
		vec!["v", "s", "code", "a", "p", "i"]
	);

	assert!(Token::Same("lens", "lens"));

	assert!(Token::Same("lens", "lenses"));

	assert!(Token::Same("ranges", "range"));

	assert!(!Token::Same("lens", "range"));

	assert_eq!(Token::Key("ProvideDefinition"), "definition");

	assert_eq!(Token::Key("PrepareCallHierarchy"), "callhierarchy");
}
